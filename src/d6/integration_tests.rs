//! Real tutor orchestration with scripted inference, synthetic references and disposable records.
use crate::{
    d3::tutor::run_with_input,
    d4::{
        compaction::Summary,
        memory, proposal,
        tests::{Fixture, StubProvider},
    },
    d6::{self, Trace},
};
use anyhow::Result;
use day_trader_tutor::rag::Passage;
use oi_kit_provider_types::{
    conversation::message::{Message, MessageContentBlock, ThinkingContentBlock},
    model::ModelConfig,
};
use opentelemetry_sdk::{
    error::{OTelSdkError, OTelSdkResult},
    trace::{InMemorySpanExporter, SpanData, SpanExporter},
};
use rmcp::model::CallToolRequestParams;
use serde_json::{json, Value};
use std::{fs, io::Cursor, sync::Arc};

// Preserve batches after scope shutdown; the SDK in-memory exporter clears on shutdown.
#[derive(Debug)]
struct KeepSpans(InMemorySpanExporter);
impl SpanExporter for KeepSpans {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        self.0.export(batch).await
    }
}

#[derive(Debug)]
struct FailedExport;
impl SpanExporter for FailedExport {
    async fn export(&self, _: Vec<SpanData>) -> OTelSdkResult {
        Err(OTelSdkError::InternalFailure(
            "synthetic export failure".into(),
        ))
    }
}

fn events(exporter: &InMemorySpanExporter, name: &str) -> Vec<Value> {
    exporter
        .get_finished_spans()
        .unwrap()
        .iter()
        .filter(|span| span.name == name)
        .flat_map(|span| &span.attributes)
        .filter(|attribute| attribute.key.as_str() == "d6.data")
        .map(|attribute| serde_json::from_str(&attribute.value.as_str()).unwrap())
        .collect()
}

fn reply(text: &str) -> (Message, Option<&'static str>) {
    (Message::assistant().with_text(text), Some("stop"))
}

fn summary() -> Summary {
    Summary {
        summary: "Synthetic summary with \"quotes\", \\slashes and Unicode 风.\nSecond line."
            .into(),
        learner_quotes: vec!["Explain planned loss.".into()],
    }
}

fn passage() -> Passage {
    Passage {
        id: "synthetic-chunk".into(),
        source_file: "synthetic-\"reference\".pdf".into(),
        page_start: 7,
        page_end: 8,
        text: "Full synthetic passage\nwith \"quotes\", \\slashes and 风.".into(),
        similarity: 0.8,
    }
}

#[tokio::test]
async fn consent_retrieval_context_and_exposed_thinking_are_lossless() -> Result<()> {
    let saved = "# Synthetic saved learning\n\nPRIVATE_FIXTURE_ONLY \"quoted\" \\text 风.\n";
    let fixture = Fixture::new(Some(saved));
    let mut message = Message::assistant().with_text("An educational answer [1].");
    message
        .content
        .push(MessageContentBlock::Thinking(ThinkingContentBlock {
            thinking: "Synthetic exposed thinking only.".into(),
            signature: "DO_NOT_EXPORT_SIGNATURE".into(),
        }));
    let provider = Arc::new(StubProvider::new(vec![(message, Some("stop"))]));
    let exporter = InMemorySpanExporter::default();
    let mut input =
        Cursor::new("2\n\n/not-a-command\n  Explain planned loss.  \n/finish\n1\n/quit\n");
    let mut queries = Vec::new();
    d6::scope(
        Trace::for_test(KeepSpans(exporter.clone())),
        run_with_input(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |query| {
                queries.push(query.to_owned());
                Ok(vec![passage()])
            },
        ),
    )
    .await?;

    assert_eq!(queries, ["Explain planned loss."]);
    let selections = events(&exporter, "selection");
    assert_eq!(
        selections
            .iter()
            .map(|event| event["choice"].clone())
            .collect::<Vec<_>>(),
        [json!(2), json!(1)]
    );
    assert_eq!(events(&exporter, "saved_context_loaded").len(), 1);
    assert_eq!(
        events(&exporter, "saved_context_loaded")[0]["saved_context"],
        memory::data_context("Saved learner record", saved)
    );
    assert_eq!(
        events(&exporter, "learner_input")[0]["text"],
        "  Explain planned loss.  "
    );
    assert_eq!(events(&exporter, "command_rejected").len(), 1);
    let retrieved = &events(&exporter, "retrieval_results")[0]["passages"][0];
    assert_eq!(retrieved["text"], passage().text);
    assert_eq!(retrieved["id"], passage().id);
    assert_eq!(retrieved["source_file"], passage().source_file);
    assert_eq!(retrieved["page_start"], 7);
    assert_eq!(retrieved["page_end"], 8);
    assert_eq!(retrieved["similarity"], 0.8);
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        events(&exporter, "grounding_selected")[0]["system_prompt"],
        requests[0].system
    );
    assert_eq!(
        events(&exporter, "tutor_completed")[0]["answer"],
        "An educational answer [1]."
    );
    let messages = events(&exporter, "response_received");
    let captured = serde_json::to_string(&messages)?;
    assert!(captured.contains("Synthetic exposed thinking only."));
    assert!(!captured.contains("DO_NOT_EXPORT_SIGNATURE"));
    assert_eq!(fs::read_to_string(&fixture.path)?, saved);
    assert!(events(&exporter, "save_requested").is_empty());
    Ok(())
}

#[tokio::test]
async fn proposal_approval_and_continue_done_capture_completed_state_transitions() -> Result<()> {
    for (approval, accepted) in [("yes", true), ("no", false)] {
        for mode in ["continue", "done"] {
            let fixture = Fixture::new(None);
            let call = CallToolRequestParams::new(proposal::TOOL_NAME).with_arguments(
                json!({"category":"stated_goals", "note":"Synthetic proposed note.", "learner_quote":"Explain planned loss."})
                    .as_object().unwrap().clone(),
            );
            let provider = Arc::new(StubProvider::new(vec![
                (
                    Message::assistant().with_tool_request("synthetic-proposal", Ok(call)),
                    Some("tool_calls"),
                ),
                reply("Educational answer [1]."),
                reply(&serde_json::to_string(&summary())?),
            ]));
            let exporter = InMemorySpanExporter::default();
            let mut input = Cursor::new(format!(
                "1\nExplain planned loss.\n{approval}\n/learned {mode} fixture\n/quit\n"
            ));
            let mut searches = 0;
            d6::scope(
                Trace::for_test(KeepSpans(exporter.clone())),
                run_with_input(
                    provider.clone(),
                    ModelConfig::new("offline-fixture"),
                    &mut input,
                    &fixture.path,
                    async |_| {
                        searches += 1;
                        Ok(vec![passage()])
                    },
                ),
            )
            .await?;
            assert_eq!(searches, 1);
            assert_eq!(provider.requests.lock().unwrap().len(), 3);
            let decisions = events(&exporter, "proposal_approval");
            assert_eq!(decisions[0]["input"], approval);
            assert_eq!(decisions[0]["approved"], accepted);
            assert_eq!(decisions[0]["saved"], false);
            let before = &events(&exporter, "save_requested")[0]["state"];
            assert_eq!(
                before["approved_notes"].as_array().unwrap().len(),
                usize::from(accepted)
            );
            let provenance = before["learner_provenance"].as_array().unwrap();
            assert_eq!(provenance.len(), 1);
            assert_eq!(
                provenance[0]["parts"][0]["content"],
                "Explain planned loss."
            );
            assert_eq!(
                events(&exporter, "summary_validated")[0]["summary"],
                serde_json::to_value(summary())?
            );
            let success = &events(&exporter, "save_succeeded")[0];
            assert_eq!(success["mode"], mode);
            assert_eq!(success["state"]["history"], json!([]));
            assert_eq!(success["state"]["approved_notes"], json!([]));
            let prompt = success["state"]["system_prompt"].as_str().unwrap();
            assert!(!prompt.contains(&passage().text));
            if mode == "continue" {
                assert_eq!(
                    success["followup"],
                    "How should we explore this topic further?"
                );
                assert_eq!(success["state"]["saved_context"], summary().context());
                assert_eq!(
                    success["state"]["learner_provenance"]
                        .as_array()
                        .unwrap()
                        .len(),
                    1
                );
            } else {
                assert_eq!(success["followup"], "Lesson saved to learnings and history cleared to start a new discussion. To load the previous learning into the discussion please start a new session and select a session with previous learnings ");
                assert_eq!(success["state"]["saved_context"], "");
                assert_eq!(success["state"]["learner_provenance"], json!([]));
            }
            let record = fs::read_to_string(&fixture.path)?;
            assert!(record.contains(summary().summary.as_str()));
            assert_eq!(record.contains("Synthetic proposed note."), accepted);
            assert!(events(&exporter, "save_duplicate").is_empty());
        }
    }
    Ok(())
}

#[tokio::test]
async fn duplicate_save_records_unchanged_in_memory_context() -> Result<()> {
    let initial = summary().record_entry("fixture", &[])?;
    let fixture = Fixture::new(None);
    memory::append(&fixture.path, &initial)?;
    let initial = fs::read_to_string(&fixture.path)?;
    let provider = Arc::new(StubProvider::new(vec![
        reply("Answer [1]."),
        reply(&serde_json::to_string(&summary())?),
    ]));
    let exporter = InMemorySpanExporter::default();
    let mut input = Cursor::new("1\nExplain planned loss.\n/learned done fixture\n/quit\n");
    d6::scope(
        Trace::for_test(KeepSpans(exporter.clone())),
        run_with_input(
            provider,
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |_| Ok(vec![passage()]),
        ),
    )
    .await?;
    assert_eq!(
        events(&exporter, "save_requested")[0]["state"],
        events(&exporter, "save_duplicate")[0]["state"]
    );
    assert!(events(&exporter, "save_succeeded").is_empty());
    assert_eq!(fs::read_to_string(&fixture.path)?, initial);
    Ok(())
}

#[tokio::test]
async fn citation_rejection_never_records_a_completed_tutor_answer() -> Result<()> {
    let fixture = Fixture::new(None);
    let exporter = InMemorySpanExporter::default();
    let provider = Arc::new(StubProvider::new(vec![reply("Unregistered [99].")]));
    let mut input = Cursor::new("1\nExplain planned loss.\n/learned\n");
    let result = d6::scope(
        Trace::for_test(KeepSpans(exporter.clone())),
        run_with_input(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |_| Ok(vec![passage()]),
        ),
    )
    .await;
    assert!(result.is_err());
    assert_eq!(
        events(&exporter, "citation_validation"),
        [json!({"rejected":true})]
    );
    assert!(events(&exporter, "tutor_completed").is_empty());
    assert!(events(&exporter, "save_requested").is_empty());
    assert_eq!(provider.requests.lock().unwrap().len(), 1);
    assert!(!fixture.path.exists());
    Ok(())
}

#[tokio::test]
async fn retrieval_failure_records_only_the_stage_and_preserves_original_error() -> Result<()> {
    let fixture = Fixture::new(None);
    let exporter = InMemorySpanExporter::default();
    let provider = Arc::new(StubProvider::new(vec![]));
    let mut input = Cursor::new("1\nExplain planned loss.\n");
    let result = d6::scope(
        Trace::for_test(KeepSpans(exporter.clone())),
        run_with_input(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |_| anyhow::bail!("synthetic-private-error"),
        ),
    )
    .await;
    assert_eq!(result.unwrap_err().to_string(), "synthetic-private-error");
    assert_eq!(events(&exporter, "failure"), [json!({"stage":"retrieval"})]);
    assert!(provider.requests.lock().unwrap().is_empty());
    assert!(!format!("{:?}", exporter.get_finished_spans()?).contains("synthetic-private-error"));
    Ok(())
}

#[tokio::test]
async fn export_failure_stops_before_saved_read_retrieval_or_model() {
    let fixture = Fixture::new(Some("Synthetic saved context that must not be loaded."));
    let provider = Arc::new(StubProvider::new(vec![]));
    let mut input = Cursor::new("2\nExplain planned loss.\n/learned\nyes\n");
    let mut searches = 0;
    let result = d6::scope(
        Trace::for_test(FailedExport),
        run_with_input(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |_| {
                searches += 1;
                Ok(vec![])
            },
        ),
    )
    .await;
    assert!(result.is_err());
    assert_eq!(searches, 0);
    assert!(provider.requests.lock().unwrap().is_empty());
    assert_eq!(
        fs::read_to_string(&fixture.path).unwrap(),
        "Synthetic saved context that must not be loaded."
    );
}

#[tokio::test]
async fn inference_summary_and_storage_failures_record_narrow_stages() -> Result<()> {
    for stage in ["tutor_inference", "summary", "save_append"] {
        let fixture = Fixture::new(None);
        let responses = match stage {
            "tutor_inference" => vec![(Message::assistant().with_text("Incomplete"), None)],
            "summary" => vec![reply("Educational answer."), reply("not summary JSON")],
            _ => vec![
                reply("Educational answer."),
                reply(&serde_json::to_string(&summary())?),
            ],
        };
        let provider = Arc::new(StubProvider::new(responses));
        let exporter = InMemorySpanExporter::default();
        let mut input = Cursor::new("1\nExplain planned loss.\n/learned done fixture\n/quit\n");
        let path = if stage == "save_append" {
            // An absent parent makes append fail without touching any existing record.
            fixture.path.join("synthetic-record.md")
        } else {
            fixture.path.clone()
        };
        let result = d6::scope(
            Trace::for_test(KeepSpans(exporter.clone())),
            run_with_input(
                provider,
                ModelConfig::new("offline-fixture"),
                &mut input,
                &path,
                async |_| Ok(vec![]),
            ),
        )
        .await;
        assert!(result.is_err(), "{stage}");
        assert_eq!(events(&exporter, "failure"), [json!({"stage":stage})]);
        assert!(events(&exporter, "save_succeeded").is_empty());
        assert!(!path.exists());
    }
    Ok(())
}

#[derive(Debug)]
struct FailAt {
    name: &'static str,
    exporter: InMemorySpanExporter,
}
impl SpanExporter for FailAt {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        if batch.iter().any(|span| span.name == self.name) {
            return Err(OTelSdkError::InternalFailure(
                "synthetic export failure".into(),
            ));
        }
        self.exporter.export(batch).await
    }
}

#[tokio::test]
async fn export_failure_at_approval_or_save_request_prevents_persistence() -> Result<()> {
    for stop_at in ["proposal_approval", "save_requested"] {
        let fixture = Fixture::new(Some("Unchanged synthetic record.\n"));
        let call = CallToolRequestParams::new(proposal::TOOL_NAME).with_arguments(
            json!({"category":"stated_goals", "note":"Synthetic proposed note.", "learner_quote":"Explain planned loss."})
                .as_object().unwrap().clone(),
        );
        let provider = Arc::new(StubProvider::new(vec![
            (
                Message::assistant().with_tool_request("synthetic-proposal", Ok(call)),
                Some("tool_calls"),
            ),
            reply("Educational answer."),
            reply(&serde_json::to_string(&summary())?),
        ]));
        let exporter = InMemorySpanExporter::default();
        let mut input =
            Cursor::new("1\nExplain planned loss.\nyes\n/learned done fixture\n/quit\n");
        let result = d6::scope(
            Trace::for_test(FailAt {
                name: stop_at,
                exporter: exporter.clone(),
            }),
            run_with_input(
                provider.clone(),
                ModelConfig::new("offline-fixture"),
                &mut input,
                &fixture.path,
                async |_| Ok(vec![]),
            ),
        )
        .await;
        assert!(result.is_err());
        let expected_requests = if stop_at == "proposal_approval" { 2 } else { 3 };
        assert_eq!(provider.requests.lock().unwrap().len(), expected_requests);
        assert_eq!(
            fs::read_to_string(&fixture.path)?,
            "Unchanged synthetic record.\n"
        );
        assert!(events(&exporter, "save_succeeded").is_empty());
        if stop_at == "proposal_approval" {
            assert!(events(&exporter, "proposal_state").is_empty());
            assert!(events(&exporter, "save_requested").is_empty());
        }
    }
    Ok(())
}

// Inspect the trace while the SDK consumes chunks: no response is exported
// before EOF (or stream error), and assembly belongs to the SDK, not D6.
type StreamItem = std::result::Result<
    (
        Option<Message>,
        Option<oi_kit_provider_types::conversation::token_usage::ProviderUsage>,
    ),
    oi_kit_provider_types::errors::ProviderError,
>;

struct ChunkedReply {
    chunks: std::collections::VecDeque<StreamItem>,
    observer: InMemorySpanExporter,
}

impl futures_core::Stream for ChunkedReply {
    type Item = StreamItem;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        assert_eq!(events(&self.observer, "request").len(), 1);
        assert!(events(&self.observer, "response_received").is_empty());
        assert!(events(&self.observer, "effects_accepted").is_empty());
        std::task::Poll::Ready(self.chunks.pop_front())
    }
}

struct ChunkedProvider {
    observer: InMemorySpanExporter,
    fail_stream: bool,
}

#[async_trait::async_trait]
impl oi_kit_provider_types::base::Provider for ChunkedProvider {
    fn get_name(&self) -> &str {
        "offline-chunked-fixture"
    }

    async fn stream(
        &self,
        _: &ModelConfig,
        _: &str,
        _: &[Message],
        _: &[rmcp::model::Tool],
    ) -> std::result::Result<
        oi_kit_provider_types::base::MessageStream,
        oi_kit_provider_types::errors::ProviderError,
    > {
        use oi_kit_provider_types::{
            conversation::token_usage::{ProviderUsage, Usage},
            errors::ProviderError,
        };
        let mut chunks = std::collections::VecDeque::from([
            Ok((
                Some(
                    Message::assistant()
                        .with_id("response-1")
                        .with_thinking("Synthetic exposed thinking.", "OMIT_SIGNATURE"),
                ),
                None,
            )),
            Ok((
                Some(
                    Message::assistant()
                        .with_id("response-1")
                        .with_text("An educational "),
                ),
                None,
            )),
            Ok((
                Some(
                    Message::assistant()
                        .with_id("response-1")
                        .with_text("answer."),
                ),
                None,
            )),
        ]);
        if self.fail_stream {
            chunks.push_back(Err(ProviderError::RequestFailed(
                "PRIVATE_STREAM_ERROR".into(),
            )));
        } else {
            chunks.push_back(Ok((
                None,
                Some(
                    ProviderUsage::new("offline-chunked-fixture".into(), Usage::default())
                        .with_finish_reasons(vec!["stop".into()]),
                ),
            )));
        }
        Ok(Box::pin(ChunkedReply {
            chunks,
            observer: self.observer.clone(),
        }))
    }
}

#[tokio::test]
async fn chunks_export_once_after_the_stream_ends_and_before_acceptance() -> Result<()> {
    let fixture = Fixture::new(None);
    let exporter = InMemorySpanExporter::default();
    let mut input = Cursor::new("1\nExplain planned loss.\n/quit\n");
    d6::scope(
        Trace::for_test(KeepSpans(exporter.clone())),
        run_with_input(
            Arc::new(ChunkedProvider {
                observer: exporter.clone(),
                fail_stream: false,
            }),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |_| Ok(vec![]),
        ),
    )
    .await?;
    let responses = events(&exporter, "response_received");
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].as_array().unwrap().len(), 1);
    let captured = serde_json::to_string(&responses)?;
    assert!(captured.contains("An educational answer."));
    assert!(captured.contains("Synthetic exposed thinking."));
    assert!(!captured.contains("OMIT_SIGNATURE"));
    assert!(events(&exporter, "message").is_empty());
    assert_eq!(
        events(&exporter, "tutor_completed")[0]["answer"],
        "An educational answer."
    );
    let spans = exporter.get_finished_spans()?;
    let response_index = spans
        .iter()
        .position(|span| span.name == "response_received")
        .unwrap();
    let accepted_index = spans
        .iter()
        .position(|span| span.name == "effects_accepted")
        .unwrap();
    assert!(response_index < accepted_index);
    let request = spans.iter().find(|span| span.name == "request").unwrap();
    let native = spans.iter().find(|span| span.name == "chat").unwrap();
    let root = spans.iter().find(|span| span.name == "tutor").unwrap();
    assert_eq!(request.parent_span_id, native.span_context.span_id());
    assert_eq!(native.parent_span_id, root.span_context.span_id());
    assert_eq!(
        spans[response_index].parent_span_id,
        root.span_context.span_id()
    );
    assert_eq!(
        spans[response_index].span_context.trace_id(),
        request.span_context.trace_id()
    );
    assert!(spans[response_index]
        .attributes
        .iter()
        .any(|attribute| attribute.key.as_str() == "d6.stage"
            && attribute.value.as_str() == "received_unvalidated"));
    assert!(!fixture.path.exists());
    Ok(())
}

#[tokio::test]
async fn failed_stream_captures_assembled_partial_content_without_accepting_it() -> Result<()> {
    let fixture = Fixture::new(None);
    let exporter = InMemorySpanExporter::default();
    let mut input = Cursor::new("1\nExplain planned loss.\n/quit\n");
    let result = d6::scope(
        Trace::for_test(KeepSpans(exporter.clone())),
        run_with_input(
            Arc::new(ChunkedProvider {
                observer: exporter.clone(),
                fail_stream: true,
            }),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |_| Ok(vec![]),
        ),
    )
    .await;
    assert!(result.is_err());
    let responses = events(&exporter, "response_received");
    assert_eq!(responses.len(), 1);
    assert!(serde_json::to_string(&responses)?.contains("An educational answer."));
    assert_eq!(events(&exporter, "effects_rejected").len(), 1);
    assert!(events(&exporter, "effects_accepted").is_empty());
    assert!(events(&exporter, "tutor_completed").is_empty());
    assert!(!format!("{:?}", exporter.get_finished_spans()?).contains("PRIVATE_STREAM_ERROR"));
    assert!(!fixture.path.exists());
    Ok(())
}

#[tokio::test]
async fn response_export_failure_prevents_tool_execution_and_followup_inference() -> Result<()> {
    use day_trader_tutor::calculator;
    let fixture = Fixture::new(None);
    let exporter = InMemorySpanExporter::default();
    let call = CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(
        json!({"entry_price":"51.20", "stop_price":"50.70", "share_count":200})
            .as_object()
            .unwrap()
            .clone(),
    );
    let provider = Arc::new(StubProvider::new(vec![(
        Message::assistant().with_tool_request("synthetic-calculation", Ok(call)),
        Some("tool_calls"),
    )]));
    let mut input = Cursor::new("1\nExplain planned loss.\n/quit\n");
    let result = d6::scope(
        Trace::for_test(FailAt {
            name: "response_received",
            exporter: exporter.clone(),
        }),
        run_with_input(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
            async |_| Ok(vec![]),
        ),
    )
    .await;
    assert_eq!(
        result.unwrap_err().to_string(),
        "tracing failed: exporter_failure [response_received]"
    );
    assert_eq!(provider.requests.lock().unwrap().len(), 1);
    assert!(events(&exporter, "effects_accepted").is_empty());
    assert!(events(&exporter, "tool_started").is_empty());
    assert!(events(&exporter, "tutor_completed").is_empty());
    assert!(!fixture.path.exists());
    Ok(())
}
