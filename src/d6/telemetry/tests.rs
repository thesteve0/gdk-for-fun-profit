use super::*;
use oi_kit_provider_types::conversation::message::{
    Message, MessageContentBlock, ThinkingContentBlock,
};
use opentelemetry_sdk::trace::InMemorySpanExporter;
use std::sync::{atomic::AtomicUsize, mpsc};

fn data(exporter: &InMemorySpanExporter) -> String {
    format!("{:?}", exporter.get_finished_spans().unwrap())
}

#[tokio::test]
async fn actual_records_are_exported_before_scope_returns_and_sdk_spans_are_parents() {
    let exporter = InMemorySpanExporter::default();
    let observer = exporter.clone();
    scope(Trace::with_exporter(KeepSpans(exporter)), async {
        assert!(observer.get_finished_spans().unwrap().is_empty());
        let native = tracing::info_span!(target: "goose::state_machine", "chat",
            "gen_ai.operation.name" = "chat", configuration = "secret-native-config");
        async {
            request(
                "system guidance",
                &Conversation::new_unvalidated([Message::user().with_text("learner question")]),
                &[],
            )?;
            let spans = observer.get_finished_spans().unwrap();
            assert_eq!(spans.len(), 1);
            assert_eq!(spans[0].name, "request");
            assert!(data(&observer).contains("learner question"));
            Ok::<_, anyhow::Error>(())
        }
        .instrument(native)
        .await?;
        Ok(())
    })
    .await
    .unwrap();
    let spans = observer.get_finished_spans().unwrap();
    let request = spans.iter().find(|span| span.name == "request").unwrap();
    let native = spans.iter().find(|span| span.name == "chat").unwrap();
    let root = spans.iter().find(|span| span.name == "tutor").unwrap();
    assert_eq!(request.parent_span_id, native.span_context.span_id());
    assert_eq!(native.parent_span_id, root.span_context.span_id());
    assert!(!data(&observer).contains("secret-native-config"));
}

#[tokio::test]
async fn failed_application_marks_root_error_without_exporting_the_error_string() {
    let exporter = InMemorySpanExporter::default();
    let observer = exporter.clone();
    let result: Result<()> = scope(Trace::with_exporter(KeepSpans(exporter)), async {
        record("learner_input", json!({"text": "synthetic question"}))?;
        anyhow::bail!("synthetic-private-application-error");
    })
    .await;
    assert_eq!(
        result.unwrap_err().to_string(),
        "synthetic-private-application-error"
    );
    let spans = observer.get_finished_spans().unwrap();
    let root = spans.iter().find(|span| span.name == "tutor").unwrap();
    assert_eq!(
        root.status,
        opentelemetry::trace::Status::error("operation failed")
    );
    assert!(!data(&observer).contains("synthetic-private-application-error"));
}

#[tokio::test]
async fn captures_exposed_thinking_and_tool_ids_but_not_metadata_signatures_or_errors() {
    let mut message = Message::assistant().with_text("visible answer");
    message
        .content
        .push(MessageContentBlock::Thinking(ThinkingContentBlock {
            thinking: "full exposed thinking".into(),
            signature: "secret-signature".into(),
        }));
    let mut raw = serde_json::to_value(&message).unwrap();
    raw["metadata"]["operationLogs"] = json!(["secret-provider-metadata"]);
    raw["content"].as_array_mut().unwrap().extend([
        json!({"type":"toolRequest", "id":"call-1", "toolCall":{"status":"success", "value":{"name":"calculator", "arguments":{"shares":"200"}, "_meta":{"token":"secret-request-meta"}}}, "metadata":{"token":"secret-request-metadata"}, "_meta":{"token":"secret-tool-meta"}}),
        json!({"type":"toolResponse", "id":"call-1", "toolResult":{"status":"success", "value":{"content":[{"type":"text", "text":"100.00", "_meta":{"token":"secret-result-meta"}}], "_meta":{"token":"secret-result-outer"}}}, "metadata":{"token":"secret-response-metadata"}}),
        json!({"type":"error", "kind":"other", "message":"secret-provider-error"}),
    ]);
    let message: Message = serde_json::from_value(raw).unwrap();
    let exporter = InMemorySpanExporter::default();
    let observer = exporter.clone();
    scope(Trace::with_exporter(KeepSpans(exporter)), async {
        record(
            "response_received",
            messages(&Conversation::new_unvalidated([message])),
        )?;
        let captured = data(&observer);
        for expected in [
            "full exposed thinking",
            "visible answer",
            "call-1",
            "calculator",
            "100.00",
            "200",
        ] {
            assert!(captured.contains(expected), "missing {expected}");
        }
        assert!(!captured.contains("secret-"));
        let spans = observer.get_finished_spans().unwrap();
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].name, "response_received");
        assert!(spans[0].attributes.iter().any(|attribute| {
            attribute.key.as_str() == "d6.stage"
                && attribute.value.as_str() == "received_unvalidated"
        }));
        assert!(spans[0].attributes.iter().any(|attribute| {
            attribute.key.as_str() == "gen_ai.output.messages"
                && attribute.value.as_str().contains("full exposed thinking")
        }));
        Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn disabled_and_unscoped_calls_do_nothing() {
    record("unscoped", json!({"text":"ignored"})).unwrap();
    scope(Trace(None), async {
        assert!(!active());
        record("disabled", json!({"text":"ignored"}))?;
        request("ignored", &Conversation::empty(), &[])?;
        record("response_received", json!([]))?;
        Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn an_unused_scope_does_not_write_an_artificial_record() {
    let exporter = InMemorySpanExporter::default();
    let observer = exporter.clone();
    scope(Trace::with_exporter(KeepSpans(exporter)), async { Ok(()) })
        .await
        .unwrap();
    assert!(observer.get_finished_spans().unwrap().is_empty());
}

#[derive(Debug)]
struct FailsOnce(AtomicUsize);

impl SpanExporter for FailsOnce {
    async fn export(&self, _batch: Vec<SpanData>) -> OTelSdkResult {
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            Err(OTelSdkError::InternalFailure(
                "secret-transport-url-and-token".into(),
            ))
        } else {
            Ok(())
        }
    }
}

#[tokio::test]
async fn export_errors_are_sticky_sanitized_and_fatal_even_if_caller_ignores_one() {
    let result = scope(
        Trace::with_exporter(FailsOnce(AtomicUsize::new(0))),
        async {
            let first = record("first_real_record", json!({"text":"question"})).unwrap_err();
            assert_eq!(
                first.to_string(),
                "tracing failed: exporter_failure [first_real_record]"
            );
            let second = record("second", json!({})).unwrap_err();
            assert_eq!(
                second.to_string(),
                "tracing failed: exporter_failure [first_real_record]"
            );
            Ok(())
        },
    )
    .await;
    assert_eq!(
        result.unwrap_err().to_string(),
        "tracing failed: exporter_failure [first_real_record]"
    );
}

#[test]
fn missing_acknowledgment_cannot_be_mistaken_for_successful_flush() {
    let trace = Trace::with_exporter(InMemorySpanExporter::default());
    let enabled = trace.0.as_ref().unwrap();
    let error = enabled.flush(Some(1), "missing").unwrap_err();
    assert_eq!(
        error.to_string(),
        "tracing failed: missing_acknowledgment [missing]"
    );
    assert!(enabled.exports.check().is_err());
    enabled.provider.shutdown().unwrap();
}

#[tokio::test]
async fn task_scopes_do_not_capture_parallel_unscoped_work() {
    let exporter = InMemorySpanExporter::default();
    let observer = exporter.clone();
    scope(Trace::with_exporter(KeepSpans(exporter)), async {
        tokio::spawn(async { record("not_inherited", json!({"text":"outside-task"})) })
            .await
            .unwrap()?;
        record("inside", json!({"text":"inside-task"}))?;
        Ok(())
    })
    .await
    .unwrap();
    assert!(data(&observer).contains("inside-task"));
    assert!(!data(&observer).contains("outside-task"));
}

#[test]
fn startup_message_shows_console_and_experiment_without_uri_secrets() {
    for (uri, console, experiment) in [
        ("http://127.0.0.1:5000", "http://127.0.0.1:5000", "0"),
        (
            "https://example.test/mlflow/?token=secret-query#secret-fragment",
            "https://example.test/mlflow",
            "27",
        ),
    ] {
        let destination = endpoint(uri).unwrap();
        assert_eq!(
            startup_message(&destination, experiment),
            format!("MLflow URL: {console}\nMLflow experiment ID: {experiment}")
        );
    }
}

#[test]
fn endpoint_validation_never_echoes_credentials() {
    assert_eq!(
        endpoint("http://localhost:5000/").unwrap(),
        "http://localhost:5000/v1/traces"
    );
    assert_eq!(
        endpoint("https://example.test/mlflow").unwrap(),
        "https://example.test/mlflow/v1/traces"
    );
    for uri in [
        "invalid-secret",
        "http://user:secret@example.test",
        "file:///tmp/secret",
    ] {
        let error = endpoint(uri).unwrap_err().to_string();
        assert!(!error.contains("secret"));
        assert!(!error.contains("example.test"));
    }
}

// The SDK's in-memory exporter normally clears itself at shutdown. Keep its
// actual exported batches available for assertions after the scope has ended.
#[derive(Debug)]
struct KeepSpans(InMemorySpanExporter);
impl SpanExporter for KeepSpans {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        self.0.export(batch).await
    }
}

// The old synchronous processor stopped waiting after five seconds. A real
// async timer on the dedicated SDK runtime must finish and acknowledge success.
#[derive(Debug)]
struct DelayedSuccess {
    inner: InMemorySpanExporter,
    calls: AtomicUsize,
}

impl SpanExporter for DelayedSuccess {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
            tokio::time::sleep(Duration::from_secs(6)).await;
        }
        self.inner.export(batch).await
    }
}

#[tokio::test(flavor = "current_thread")]
async fn six_second_async_export_succeeds_on_the_dedicated_sdk_runtime() {
    let observer = InMemorySpanExporter::default();
    scope(
        Trace::with_exporter(DelayedSuccess {
            inner: observer.clone(),
            calls: AtomicUsize::new(0),
        }),
        async {
            record("response_received", json!([{"text": "delayed answer"}]))?;
            let spans = observer.get_finished_spans().unwrap();
            assert_eq!(spans.len(), 1);
            assert_eq!(spans[0].name, "response_received");
            Ok(())
        },
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn ignored_export_failure_marks_root_error_and_survives_sdk_error_mapping() {
    // The first failed batch is discarded; the root succeeds and is observable.
    #[derive(Debug)]
    struct FailFirstAndKeepRoot {
        first: FailsOnce,
        observer: InMemorySpanExporter,
    }
    impl SpanExporter for FailFirstAndKeepRoot {
        async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
            self.first.export(Vec::new()).await?;
            self.observer.export(batch).await
        }
    }
    for erased_by_sdk in [false, true] {
        let observer = InMemorySpanExporter::default();
        let trace = Trace::with_exporter(FailFirstAndKeepRoot {
            first: FailsOnce(AtomicUsize::new(0)),
            observer: observer.clone(),
        });
        let result: Result<()> = scope(trace, async {
            let _ = record("response_received", json!([]));
            if erased_by_sdk {
                anyhow::bail!("SDK erased the original tracing error");
            }
            Ok(())
        })
        .await;
        assert_eq!(
            result.unwrap_err().to_string(),
            "tracing failed: exporter_failure [response_received]"
        );
        let spans = observer.get_finished_spans().unwrap();
        let root = spans.iter().find(|span| span.name == "tutor").unwrap();
        assert_eq!(
            root.status,
            opentelemetry::trace::Status::error("operation failed")
        );
        assert!(!data(&observer).contains("secret-"));
    }
}

#[derive(Debug)]
struct FailingFinalization {
    fail_from: usize,
    calls: AtomicUsize,
    shutdown: mpsc::Sender<()>,
}

impl SpanExporter for FailingFinalization {
    async fn export(&self, _batch: Vec<SpanData>) -> OTelSdkResult {
        if self.calls.fetch_add(1, Ordering::SeqCst) >= self.fail_from {
            Err(OTelSdkError::InternalFailure("secret-export-error".into()))
        } else {
            Ok(())
        }
    }

    fn shutdown_with_timeout(&self, _timeout: Duration) -> OTelSdkResult {
        self.shutdown.send(()).unwrap();
        Err(OTelSdkError::InternalFailure(
            "secret-shutdown-error".into(),
        ))
    }
}

#[tokio::test]
async fn first_trace_failure_survives_failed_final_flush_and_shutdown_is_attempted() {
    let (shutdown, observed_shutdown) = mpsc::channel();
    let result = scope(
        Trace::with_exporter(FailingFinalization {
            fail_from: 0,
            calls: AtomicUsize::new(0),
            shutdown,
        }),
        async {
            let _ = record("response_received", json!([]));
            Ok(())
        },
    )
    .await;
    observed_shutdown.recv().unwrap();
    assert_eq!(
        result.unwrap_err().to_string(),
        "tracing failed: exporter_failure [response_received]"
    );
}

#[tokio::test]
async fn finalization_failure_does_not_mask_the_original_application_error() {
    let (shutdown, observed_shutdown) = mpsc::channel();
    let result: Result<()> = scope(
        Trace::with_exporter(FailingFinalization {
            fail_from: 1,
            calls: AtomicUsize::new(0),
            shutdown,
        }),
        async {
            record("learner_input", json!({"text": "question"}))?;
            anyhow::bail!("original application error");
        },
    )
    .await;
    observed_shutdown.recv().unwrap();
    assert_eq!(
        result.unwrap_err().to_string(),
        "original application error"
    );
}

#[tokio::test]
async fn processor_control_errors_are_not_reported_as_failed_exporter_writes() {
    let trace = Trace::with_exporter(InMemorySpanExporter::default());
    let enabled = trace.0.as_ref().unwrap();
    enabled.provider.shutdown().unwrap();
    let error = enabled.flush(None, "request").unwrap_err();
    assert_eq!(
        error.to_string(),
        "tracing failed: processor_flush_failure [request]"
    );
}
