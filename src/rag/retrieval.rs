//! A fresh local embedding request and read-only nearest-passage query per learner question.
use anyhow::{anyhow, ensure, Context, Result};
use reqwest::{redirect::Policy, Client, Url};
use serde_json::{json, Value};
use std::env;
use tokio_postgres::{Config, NoTls};

use super::Passage;

// Address/database/role match presentation/start-infra.sh; authentication lives in .env.
const DEFAULT_DATABASE_URL: &str = "host=127.0.0.1 port=55432 dbname=harrier user=retrieval_reader";
const COLLECTION: &str = "harrier-llamacpp-test-511-v1";
const MODEL: &str = "microsoft/harrier-oss-v1-0.6b";
const REVISION: &str = "f9b9dc8d367d443f2479d27aa5d8d2850c0774ee";
const RUNTIME_MODEL: &str = "TheSteve0/harrier-oss-v1-0.6b-GGUF";
// Collection identity includes its preparation profile; we do not require server build equality.
const PROFILE: &str = "harrier-llamacpp-f16-last-l2-web-search-v1-gguf-02b8bc790139170d3710b411777342945c0b36d35fdaf0e24684c2d3e135a23b-build-b11429-d81235049";
const DIMENSIONS: usize = 1024;
const MAX_TOKENS: usize = 32768;
const QUERY_PREFIX: &str =
    "Instruct: Given a web search query, retrieve relevant passages that answer the query\nQuery: ";
const COLLECTION_SQL: &str = "SELECT json_build_object(
    'model',model,'revision',revision,'profile',profile,'dimensions',dimensions)
    FROM retrieval.collections WHERE collection_id=$1";
const QUERY_SQL: &str = "SELECT p.chunk_id,d.source_file,p.page_start,p.page_end,p.passage,
    (1-(p.embedding <=> $2::text::halfvec(1024)))::double precision AS similarity
    FROM retrieval.passages p
    JOIN retrieval.documents d USING(collection_id,document_id)
    WHERE p.collection_id=$1
    ORDER BY p.embedding <=> $2::text::halfvec(1024) LIMIT 3";

/// Return the nearest three passages. The caller decides which scores are useful.
pub async fn search(question: &str) -> Result<Vec<Passage>> {
    let prepared = prepared_query(question)?;
    let origin = embedding_url(&match env::var("HARRIER_URL") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => "http://127.0.0.1:9999".to_owned(),
        Err(_) => anyhow::bail!("HARRIER_URL is invalid"),
    })?;
    let http = Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .retry(reqwest::retry::never())
        .build()?;
    let (mut database, connection) = configured_database()?.connect(NoTls).await?;
    // tokio-postgres needs its connection future driven while queries are awaited.
    let _connection = tokio::spawn(connection);
    let transaction = database.build_transaction().read_only(true).start().await?;
    let is_reader: bool = transaction
        .query_one("SELECT current_user = 'retrieval_reader'", &[])
        .await?
        .try_get(0)?;
    ensure!(is_reader, "retrieval requires the retrieval_reader role");
    let metadata: Value = transaction
        .query_one(COLLECTION_SQL, &[&COLLECTION])
        .await?
        .try_get(0)?;
    check_collection(&metadata)?;

    let props = service_json(&http, &origin, "props", None).await?;
    let models = service_json(&http, &origin, "v1/models", None).await?;
    let slot_context = check_runtime(&props, &models)?;
    let tokenized = service_json(
        &http,
        &origin,
        "tokenize",
        Some(json!({"content":prepared,"add_special":true,"parse_special":true})),
    )
    .await?;
    let tokens = check_tokens(&tokenized, slot_context)?;
    let response = service_json(
        &http,
        &origin,
        "v1/embeddings",
        Some(json!({
            "model":RUNTIME_MODEL,"input":[prepared],
            "encoding_format":"float","embd_normalize":2
        })),
    )
    .await?;
    let vector = serde_json::to_string(&check_embedding(&response, tokens)?)?;
    let rows = transaction
        .query(QUERY_SQL, &[&COLLECTION, &vector])
        .await?;
    let mut passages = Vec::new();
    for row in rows {
        passages.push(Passage {
            id: row.try_get("chunk_id")?,
            source_file: row.try_get("source_file")?,
            page_start: row.try_get("page_start")?,
            page_end: row.try_get("page_end")?,
            text: row.try_get("passage")?,
            similarity: row.try_get("similarity")?,
        });
    }
    transaction.commit().await?;
    Ok(passages)
}

fn prepared_query(question: &str) -> Result<String> {
    ensure!(!question.trim().is_empty(), "retrieval question is blank");
    Ok(format!("{QUERY_PREFIX}{question}"))
}

// Configuration is supplied by the operator, not inferred from learner or reference text.
fn embedding_url(raw: &str) -> Result<Url> {
    Url::parse(raw).map_err(|_| anyhow!("HARRIER_URL is invalid"))
}

fn configured_database() -> Result<Config> {
    let url = match env::var("RETRIEVAL_DATABASE_URL") {
        Ok(value) => value,
        Err(env::VarError::NotPresent) => DEFAULT_DATABASE_URL.to_owned(),
        Err(_) => anyhow::bail!("RETRIEVAL_DATABASE_URL is invalid"),
    };
    database_config(&url)
}

fn database_config(raw: &str) -> Result<Config> {
    // Parser errors can include connection text; do not expose its credentials.
    raw.parse()
        .map_err(|_| anyhow!("retrieval database configuration is invalid"))
}

async fn service_json(
    http: &Client,
    origin: &Url,
    route: &str,
    body: Option<Value>,
) -> Result<Value> {
    let url = origin.join(route)?;
    let request = match body {
        Some(body) => http.post(url).json(&body),
        None => http.get(url),
    };
    let response = request.send().await?;
    ensure!(
        response.status().is_success(),
        "embedding service returned an unsuccessful status"
    );
    Ok(response.json().await?)
}

fn check_collection(metadata: &Value) -> Result<()> {
    ensure!(
        metadata["model"] == MODEL
            && metadata["revision"] == REVISION
            && metadata["profile"] == PROFILE
            && metadata["dimensions"] == DIMENSIONS,
        "retrieval collection embedding profile is incompatible"
    );
    Ok(())
}

fn check_runtime(props: &Value, models: &Value) -> Result<usize> {
    let entries = models["data"]
        .as_array()
        .context("embedding model inventory is invalid")?;
    let context = props["default_generation_settings"]["n_ctx"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .context("embedding slot context is invalid")?;
    ensure!(
        entries.len() == 1
            && props["model_alias"] == RUNTIME_MODEL
            && props["model_ftype"] == "F16",
        "embedding runtime identity is incompatible"
    );
    let model = &entries[0];
    ensure!(
        model["id"] == RUNTIME_MODEL
            && model["meta"]["ftype"] == "F16"
            && model["meta"]["n_embd"] == DIMENSIONS
            && model["meta"]["n_ctx_train"] == MAX_TOKENS
            && model["meta"]["n_ctx"].as_u64() == Some(context as u64)
            && (1..=MAX_TOKENS).contains(&context),
        "embedding dimensions, format or context are incompatible"
    );
    Ok(context)
}

fn check_tokens(response: &Value, slot_context: usize) -> Result<usize> {
    let tokens = response["tokens"]
        .as_array()
        .context("embedding tokenizer response is invalid")?;
    ensure!(
        !tokens.is_empty()
            && tokens.iter().all(|token| token.as_u64().is_some())
            && tokens.len() <= slot_context.min(MAX_TOKENS),
        "embedding tokenization is invalid or exceeds context; truncation is forbidden"
    );
    Ok(tokens.len())
}

fn check_embedding(response: &Value, tokens: usize) -> Result<Vec<f64>> {
    let data = response["data"]
        .as_array()
        .context("embedding response data is invalid")?;
    ensure!(
        tokens > 0
            && response["model"] == RUNTIME_MODEL
            && data.len() == 1
            && data[0]["index"].as_u64() == Some(0)
            && response["usage"]["prompt_tokens"].as_u64() == Some(tokens as u64)
            && response["usage"]["total_tokens"].as_u64() == Some(tokens as u64),
        "embedding identity, index or preflight token usage does not match"
    );
    let values = data[0]["embedding"]
        .as_array()
        .context("embedding vector is missing")?;
    ensure!(values.len() == DIMENSIONS, "embedding dimensions differ");
    let vector: Vec<f64> = values
        .iter()
        .map(|value| {
            value
                .as_f64()
                .filter(|value| value.is_finite())
                .context("embedding values must be finite numbers")
        })
        .collect::<Result<_>>()?;
    let norm = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
    ensure!(
        (norm - 1.0).abs() <= 0.002,
        "embedding is not L2 normalized"
    );
    Ok(vector)
}

#[cfg(test)]
mod tests;
