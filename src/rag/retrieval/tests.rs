use super::*;

fn collection() -> Value {
    json!({"model":MODEL,"revision":REVISION,"profile":PROFILE,"dimensions":DIMENSIONS})
}

fn runtime() -> (Value, Value) {
    (
        json!({
            "model_alias":RUNTIME_MODEL,"model_ftype":"F16",
            "default_generation_settings":{"n_ctx":1024}
        }),
        json!({"data":[{
            "id":RUNTIME_MODEL,
            "meta":{"ftype":"F16","n_embd":DIMENSIONS,"n_ctx_train":MAX_TOKENS,"n_ctx":1024}
        }]}),
    )
}

fn embedding() -> Value {
    json!({
        "model":RUNTIME_MODEL,
        "data":[{"index":0,"embedding":vec![1.0 / 32.0; DIMENSIONS]}],
        "usage":{"prompt_tokens":3,"total_tokens":3}
    })
}

#[test]
fn prepares_the_exact_query_instruction_without_changing_the_question() {
    let question = "  What is a stop order?\n";
    assert_eq!(
        prepared_query(question).unwrap(),
        format!("Instruct: Given a web search query, retrieve relevant passages that answer the query\nQuery: {question}")
    );
    assert!(prepared_query(" \t\n").is_err());
}

#[test]
fn supplied_configuration_is_parsed_without_connecting_or_echoing_credentials() {
    assert_eq!(
        embedding_url("http://127.0.0.1:9999").unwrap().as_str(),
        "http://127.0.0.1:9999/"
    );
    assert!(embedding_url("not a URL").is_err());
    let config = database_config("host=localhost user=retrieval_reader dbname=synthetic").unwrap();
    assert_eq!(config.get_user(), Some("retrieval_reader"));
    // The PostgreSQL driver keeps its normal host/socket configuration behavior.
    assert!(database_config("host=/tmp user=retrieval_reader").is_ok());
    let error = database_config("not_a_setting=synthetic-private-value")
        .err()
        .unwrap();
    assert!(!format!("{error:#}").contains("synthetic-private-value"));
}

#[test]
fn collection_requires_the_exact_compatible_profile() {
    check_collection(&collection()).unwrap();
    for (field, value) in [
        ("model", json!("another-model")),
        ("revision", json!("another-revision")),
        ("profile", json!("harrier-test-511-v1")),
        ("dimensions", json!(768)),
        ("profile", Value::Null),
    ] {
        let mut metadata = collection();
        metadata[field] = value;
        assert!(check_collection(&metadata).is_err(), "{field}");
    }
    assert_eq!(COLLECTION, "harrier-llamacpp-test-511-v1");
}

#[test]
fn runtime_uses_exposed_model_and_context_not_server_build_equality() {
    let (mut props, mut models) = runtime();
    props["build_info"] = json!("a-different-build");
    assert_eq!(check_runtime(&props, &models).unwrap(), 1024);
    props["default_generation_settings"]["n_ctx"] = json!(512);
    models["data"][0]["meta"]["n_ctx"] = json!(512);
    assert_eq!(check_runtime(&props, &models).unwrap(), 512);
    models["data"][0]["meta"]["n_ctx"] = json!(1024);
    assert!(check_runtime(&props, &models).is_err());
}

#[test]
fn incompatible_or_missing_runtime_shapes_fail() {
    let (props, models) = runtime();
    for (pointer, value) in [
        ("/model_alias", json!("another-model")),
        ("/model_ftype", json!("Q8_0")),
        ("/default_generation_settings/n_ctx", json!(0)),
        ("/default_generation_settings/n_ctx", json!(-1)),
        ("/default_generation_settings/n_ctx", Value::Null),
    ] {
        let mut changed = props.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        assert!(check_runtime(&changed, &models).is_err(), "{pointer}");
    }
    for (pointer, value) in [
        ("/data", json!([])),
        ("/data", json!([{}, {}])),
        ("/data/0/id", json!("another-model")),
        ("/data/0/meta/ftype", json!("Q8_0")),
        ("/data/0/meta/n_embd", json!(768)),
        ("/data/0/meta/n_ctx_train", json!(8192)),
    ] {
        let mut changed = models.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        assert!(check_runtime(&props, &changed).is_err(), "{pointer}");
    }
    assert!(check_runtime(&Value::Null, &Value::Null).is_err());
}

#[test]
fn token_preflight_rejects_oversize_inputs_instead_of_truncating() {
    let tokens = json!({"tokens":[1, 2, 3]});
    assert_eq!(check_tokens(&tokens, 3).unwrap(), 3);
    assert!(check_tokens(&tokens, 2).is_err());
    assert!(check_tokens(&tokens, 0).is_err());
    assert!(check_tokens(&json!({"tokens":vec![1; MAX_TOKENS + 1]}), MAX_TOKENS + 1).is_err());
    for response in [
        Value::Null,
        json!({"tokens":[]}),
        json!({"tokens":[-1]}),
        json!({"tokens":[1.5]}),
        json!({"tokens":["1"]}),
    ] {
        assert!(check_tokens(&response, 1024).is_err());
    }
}

#[test]
fn singleton_embedding_must_match_alias_index_and_preflight_usage() {
    assert_eq!(check_embedding(&embedding(), 3).unwrap().len(), DIMENSIONS);
    assert!(check_embedding(&embedding(), 0).is_err());
    assert!(check_embedding(&embedding(), 4).is_err());
    for (pointer, value) in [
        ("/model", json!("another-model")),
        ("/data", json!([])),
        ("/data", json!([{}, {}])),
        ("/data/0/index", json!(1)),
        ("/data/0/index", json!(-1)),
        ("/usage/prompt_tokens", json!(2)),
        ("/usage/total_tokens", json!(2)),
        ("/usage", Value::Null),
    ] {
        let mut response = embedding();
        *response.pointer_mut(pointer).unwrap() = value;
        assert!(check_embedding(&response, 3).is_err(), "{pointer}");
    }
}

#[test]
fn vectors_require_finite_numbers_correct_dimensions_and_l2_normalization() {
    for vector in [
        json!(vec![0.0; DIMENSIONS]),
        json!(vec![1.0; DIMENSIONS]),
        json!(vec![1.0 / 32.0; DIMENSIONS - 1]),
        json!(vec![1.0 / 32.0; DIMENSIONS + 1]),
        json!(vec![1e308; DIMENSIONS]),
    ] {
        let mut response = embedding();
        response["data"][0]["embedding"] = vector;
        assert!(check_embedding(&response, 3).is_err());
    }
    for invalid_number in [Value::Null, json!("NaN"), json!("Infinity")] {
        let mut response = embedding();
        response["data"][0]["embedding"][0] = invalid_number;
        assert!(check_embedding(&response, 3).is_err());
    }
}

#[test]
fn nearest_query_is_collection_scoped_parameterized_and_sorted() {
    assert!(QUERY_SQL.contains("WHERE p.collection_id=$1"));
    assert!(QUERY_SQL.contains("ORDER BY p.embedding <=> $2::text::halfvec(1024) LIMIT 3"));
    assert!(!QUERY_SQL.contains("0.55"));
}

#[test]
fn database_defaults_and_overrides_are_resolved_without_connecting() -> Result<()> {
    use std::process::Command;
    use tokio_postgres::config::Host;

    const CHILD: &str = "DAY_TRADER_TUTOR_DATABASE_TEST_CHILD";
    if let Ok(mode) = env::var(CHILD) {
        if mode == "invalid" {
            let error = configured_database().expect_err("bad config must fail");
            assert!(!format!("{error:#}").contains("synthetic-private-value"));
            return Ok(());
        }
        let config = configured_database()?;
        if mode == "default" {
            assert_eq!(config.get_hosts(), &[Host::Tcp("127.0.0.1".to_owned())]);
            assert_eq!(config.get_ports(), &[55432]);
            assert_eq!(config.get_dbname(), Some("harrier"));
            assert_eq!(config.get_user(), Some("retrieval_reader"));
            assert!(config.get_password().is_none());
        } else {
            assert_eq!(config.get_hosts(), &[Host::Tcp("synthetic".to_owned())]);
            assert_eq!(config.get_ports(), &[1234]);
            assert_eq!(config.get_dbname(), Some("fixture"));
            assert_eq!(config.get_user(), Some("fixture_reader"));
            assert_eq!(config.get_password(), Some(&b"not-a-secret"[..]));
        }
        return Ok(());
    }
    for mode in ["default", "override", "invalid"] {
        let mut child = Command::new(env::current_exe()?);
        child.args([
            "--exact",
            "rag::retrieval::tests::database_defaults_and_overrides_are_resolved_without_connecting",
            "--nocapture",
        ])
        .env(CHILD, mode)
        .env_remove("RETRIEVAL_DATABASE_URL");
        if mode == "override" {
            child.env(
                "RETRIEVAL_DATABASE_URL",
                "host=synthetic port=1234 dbname=fixture user=fixture_reader password=not-a-secret",
            );
        } else if mode == "invalid" {
            child.env(
                "RETRIEVAL_DATABASE_URL",
                "not_a_setting=synthetic-private-value",
            );
        }
        let output = child.output()?;
        ensure!(
            output.status.success(),
            "isolated database config test ({mode}) failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}
