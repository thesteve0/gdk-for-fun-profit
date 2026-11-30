//! App snapshots and native SDK spans share one scoped OpenTelemetry trace.
//! Snapshots are raw application context, not byte-exact provider wire requests.
use std::{
    collections::HashMap,
    future::Future,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

use anyhow::{anyhow, ensure, Result};
use day_trader_tutor::display_control::print_status;
use oi_kit_provider_types::conversation::{message::MessageContentBlock, Conversation};
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::{WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::{
    error::{OTelSdkError, OTelSdkResult},
    runtime,
    trace::{
        span_processor_with_async_runtime::BatchSpanProcessor, Sampler, SdkTracerProvider,
        SpanData, SpanExporter,
    },
    Resource,
};
use rmcp::model::Tool;
use serde_json::{json, Value};
use tracing::{instrument::WithSubscriber, Instrument};
use tracing_opentelemetry::OpenTelemetrySpanExt;
use tracing_subscriber::{filter::filter_fn, layer::SubscriberExt, Layer};

tokio::task_local! {
    static ACTIVE_TRACE: Trace;
}

pub(crate) struct Trace(Option<Enabled>);

struct Enabled {
    provider: SdkTracerProvider,
    dispatch: tracing::Dispatch,
    exports: Arc<Exports>,
}

impl Trace {
    /// Configure tracing and announce its destination, without a probe or test span.
    pub(crate) fn from_env() -> Result<Self> {
        let enabled = std::env::var("D6_TRACE").unwrap_or_else(|_| "true".into());
        ensure!(
            matches!(enabled.as_str(), "true" | "false"),
            "D6_TRACE must be true or false"
        );
        if enabled == "false" {
            print_status("MLflow tracing disabled (D6_TRACE=false).");
            return Ok(Self(None));
        }
        let uri =
            std::env::var("MLFLOW_TRACKING_URI").unwrap_or_else(|_| "http://127.0.0.1:5000".into());
        let endpoint = endpoint(&uri)?;
        let experiment = std::env::var("MLFLOW_EXPERIMENT_ID").unwrap_or_else(|_| "0".into());
        ensure!(
            !experiment.is_empty() && experiment.bytes().all(|byte| byte.is_ascii_digit()),
            "MLFLOW_EXPERIMENT_ID must contain ASCII digits only"
        );

        let banner = startup_message(&endpoint, &experiment);
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .map_err(|_| anyhow!("could not construct tracing HTTP client"))?;
        let exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_http()
            .with_protocol(opentelemetry_otlp::Protocol::HttpBinary)
            .with_endpoint(endpoint)
            .with_http_client(client)
            .with_headers(HashMap::from([(
                "x-mlflow-experiment-id".into(),
                experiment,
            )]))
            .build()
            .map_err(|_| anyhow!("could not construct tracing exporter"))?;
        let trace = Self::with_exporter(exporter);
        print_status(&banner);
        Ok(trace)
    }

    #[cfg(test)]
    pub(crate) fn for_test(exporter: impl SpanExporter + 'static) -> Self {
        Self::with_exporter(exporter)
    }

    fn with_exporter(exporter: impl SpanExporter + 'static) -> Self {
        let exports = Arc::new(Exports::default());
        // This SDK runtime owns a dedicated thread, so synchronous flushes do
        // not block the async exporter on the application's current-thread runtime.
        let processor = BatchSpanProcessor::builder(
            CheckedExporter {
                inner: exporter,
                exports: exports.clone(),
            },
            runtime::TokioCurrentThread,
        )
        .build();
        let provider = SdkTracerProvider::builder()
            .with_sampler(Sampler::AlwaysOn)
            .with_resource(
                Resource::builder_empty()
                    .with_service_name("day-trader-tutor")
                    .build(),
            )
            .with_span_processor(processor)
            .build();
        let layer = tracing_opentelemetry::layer()
            .with_tracer(provider.tracer("d6"))
            .with_filter(filter_fn(|metadata| {
                // Native SDK span hierarchy, not logs (which can contain errors).
                metadata.is_span() && matches!(metadata.target(), "d6" | "goose::state_machine")
            }));
        let dispatch = tracing::Dispatch::new(tracing_subscriber::registry().with(layer));
        Self(Some(Enabled {
            provider,
            dispatch,
            exports,
        }))
    }
}

// Use the validated export destination, never the raw URI's query or fragment.
fn startup_message(endpoint: &str, experiment: &str) -> String {
    let console = endpoint
        .strip_suffix("/v1/traces")
        .expect("OTLP trace endpoint");
    format!("MLflow URL: {console}\nMLflow experiment ID: {experiment}")
}

fn endpoint(uri: &str) -> Result<String> {
    let mut url = reqwest::Url::parse(uri).map_err(|_| anyhow!("invalid MLflow tracking URI"))?;
    ensure!(
        matches!(url.scheme(), "http" | "https") && url.host_str().is_some(),
        "invalid MLflow tracking URI"
    );
    ensure!(
        url.username().is_empty() && url.password().is_none(),
        "MLflow tracking URI must not contain credentials"
    );
    url.set_path(&format!("{}/v1/traces", url.path().trim_end_matches('/')));
    url.set_query(None);
    url.set_fragment(None);
    Ok(url.into())
}

/// The dispatch is installed on every poll, not globally or across an await.
/// Task-local scope is intentionally not inherited by newly spawned tasks.
pub(crate) async fn scope<T>(trace: Trace, future: impl Future<Output = Result<T>>) -> Result<T> {
    let Some(enabled) = &trace.0 else {
        return ACTIVE_TRACE.scope(trace, future).await;
    };
    let dispatch = enabled.dispatch.clone();
    let root =
        tracing::dispatcher::with_default(&dispatch, || tracing::info_span!(target: "d6", "tutor"));
    ACTIVE_TRACE
        .scope(
            trace,
            async move {
                let result = future.instrument(root.clone()).await;
                // Preserve a trace failure even when SDK/tool error mapping erased
                // it. Otherwise an application error predates finalization errors.
                let prior_failure = ACTIVE_TRACE
                    .with(|trace| trace.0.as_ref().expect("enabled trace").exports.failure());
                if result.is_err() || prior_failure.is_some() {
                    root.set_status(opentelemetry::trace::Status::error("operation failed"));
                }
                // No fabricated startup/confirmation span. An unused scope writes nothing.
                let serial = ACTIVE_TRACE.with(|trace| {
                    let enabled = trace.0.as_ref().expect("enabled trace");
                    if enabled.exports.next.load(Ordering::SeqCst) == 0 {
                        return None;
                    }
                    Some(enabled.exports.mark(&root, "tutor"))
                });
                drop(root);
                ACTIVE_TRACE.with(|trace| {
                    let enabled = trace.0.as_ref().expect("enabled trace");
                    // Always attempt both, even with an already-latched failure.
                    let _ = enabled.flush(serial, "tutor");
                    if enabled.provider.shutdown().is_err() {
                        enabled.exports.fail("processor_shutdown_failure", "tutor");
                    }
                    if let Some(failure) = prior_failure {
                        return Err(failure.error());
                    }
                    let value = result?;
                    enabled.exports.check()?;
                    Ok(value)
                })
            }
            .with_subscriber(dispatch),
        )
        .await
}

/// A short child span is ended and flushed before returning to the caller.
/// Only full application content explicitly handed here is captured.
pub(crate) fn record(name: &'static str, data: Value) -> Result<()> {
    ACTIVE_TRACE
        .try_with(|trace| {
            let Some(enabled) = &trace.0 else {
                return Ok(());
            };
            enabled.exports.check()?;
            let span = tracing::info_span!(target: "d6", "record", otel.name = name);
            let serial = enabled.exports.mark(&span, name);
            span.set_attribute("d6.data", data.to_string());
            if name == "response_received" {
                span.set_attribute("d6.stage", "received_unvalidated");
            }
            match name {
                "request" => {
                    span.set_attribute("gen_ai.operation.name", "chat");
                    span.set_attribute(
                        "gen_ai.system_instructions",
                        json!([{ "type": "text", "content": data["system_prompt"] }]).to_string(),
                    );
                    span.set_attribute("gen_ai.input.messages", data["messages"].to_string());
                    span.set_attribute("gen_ai.tool.definitions", data["tools"].to_string());
                }
                "response_received" => {
                    span.set_attribute("gen_ai.output.messages", data.to_string())
                }
                _ => {}
            }
            drop(span);
            enabled.flush(Some(serial), name)
        })
        .unwrap_or(Ok(()))
}

pub(crate) fn request(
    system_prompt: &str,
    conversation: &Conversation,
    tools: &[Tool],
) -> Result<()> {
    if !active() {
        return Ok(());
    }
    let tools: Vec<_> = tools
        .iter()
        .map(|tool| {
            json!({
                "type": "function", "name": tool.name, "description": tool.description,
                "parameters": tool.input_schema, "output_schema": tool.output_schema,
            })
        })
        .collect();
    record(
        "request",
        json!({
            "snapshot": "raw application context; not byte-exact SDK wire",
            "system_prompt": system_prompt, "messages": messages(conversation), "tools": tools,
        }),
    )
}

fn active() -> bool {
    ACTIVE_TRACE
        .try_with(|trace| trace.0.is_some())
        .unwrap_or(false)
}

/// Explicit content projection: thinking is included; signatures, opaque provider
/// metadata, protocol metadata and error strings are not conversation content.
pub(crate) fn messages(conversation: &Conversation) -> Value {
    Value::Array(conversation.messages().iter().map(|message| {
        let parts: Vec<_> = message.content.iter().filter_map(|block| match block {
            MessageContentBlock::Text(text) => Some(json!({"type": "text", "content": text.text})),
            MessageContentBlock::Thinking(thinking) => Some(json!({"type": "reasoning", "content": thinking.thinking})),
            MessageContentBlock::ToolRequest(request) => Some(match &request.tool_call {
                Ok(call) => json!({"type": "tool_call", "id": request.id, "name": call.name, "arguments": call.arguments}),
                Err(_) => json!({"type": "tool_call", "id": request.id, "failed": true}),
            }),
            MessageContentBlock::ToolResponse(response) => Some(match &response.tool_result {
                Ok(result) => json!({
                    "type": "tool_call_response", "id": response.id,
                    "result": clean_content(serde_json::to_value(&result.content).expect("JSON tool content")),
                    "structured_content": clean_content(serde_json::to_value(&result.structured_content).expect("JSON tool content")),
                    "is_error": result.is_error,
                }),
                _ => json!({"type": "tool_call_response", "id": response.id, "failed": true}),
            }),
            MessageContentBlock::Image(image) => Some(json!({"type": "image", "mime_type": image.mime_type, "data": image.data})),
            MessageContentBlock::Document(document) => Some(json!({"type": "document", "mime_type": document.mime_type, "data": document.data, "name": document.name})),
            _ => None,
        }).collect();
        json!({"role": message.role, "id": message.id, "parts": parts})
    }).collect())
}

fn clean_content(mut value: Value) -> Value {
    match &mut value {
        Value::Object(object) => {
            object.retain(|key, _| {
                !matches!(
                    key.as_str(),
                    "_meta" | "metadata" | "annotations" | "signature"
                )
            });
            for child in object.values_mut() {
                *child = clean_content(child.take());
            }
        }
        Value::Array(values) => {
            for child in values {
                *child = clean_content(child.take());
            }
        }
        _ => {}
    }
    value
}

#[derive(Clone, Copy, Debug)]
struct Failure {
    category: &'static str,
    record: &'static str,
}

impl Failure {
    fn error(self) -> anyhow::Error {
        // Categories and record names are local constants, never transport text.
        anyhow!("tracing failed: {} [{}]", self.category, self.record)
    }
}

#[derive(Debug, Default)]
struct Exports {
    failure: Mutex<Option<Failure>>,
    pending: Mutex<Option<(u64, &'static str)>>,
    next: AtomicU64,
    acknowledged: AtomicU64,
}

impl Exports {
    fn failure(&self) -> Option<Failure> {
        *self.failure.lock().expect("trace failure lock")
    }

    fn fail(&self, category: &'static str, record: &'static str) {
        self.failure
            .lock()
            .expect("trace failure lock")
            .get_or_insert(Failure { category, record });
    }

    fn check(&self) -> Result<()> {
        match self.failure() {
            Some(failure) => Err(failure.error()),
            None => Ok(()),
        }
    }

    fn mark(&self, span: &tracing::Span, name: &'static str) -> u64 {
        let serial = self.next.fetch_add(1, Ordering::SeqCst) + 1;
        *self.pending.lock().expect("trace record lock") = Some((serial, name));
        span.set_attribute("d6.record_id", serial as i64);
        serial
    }

    fn record_name(&self, serial: u64) -> &'static str {
        self.pending
            .lock()
            .expect("trace record lock")
            .filter(|(pending, _)| *pending == serial)
            .map_or("sdk_span", |(_, name)| name)
    }
}

impl Enabled {
    fn flush(&self, serial: Option<u64>, name: &'static str) -> Result<()> {
        if self.provider.force_flush().is_err() {
            // An actual exporter error is latched inside CheckedExporter first.
            // Queue/channel/processor failures are not evidence of a failed write.
            self.exports.fail("processor_flush_failure", name);
        }
        self.exports.check()?;
        if let Some(serial) = serial {
            // A successful flush alone misses SDK queue overflow. Only this
            // exact record reaching a successful exporter batch acknowledges it.
            if self.exports.acknowledged.load(Ordering::SeqCst) != serial {
                self.exports.fail("missing_acknowledgment", name);
                self.exports.check()?;
            }
        }
        Ok(())
    }
}

/// Keep the standard OTLP transport. Latch failures because batch auto-exports
/// otherwise only log them, and a later force_flush can misleadingly succeed.
/// Acknowledgment means exporter success, not durable storage: this pinned OTLP
/// exporter does not surface server partial-success rejections as an error.
#[derive(Debug)]
struct CheckedExporter<E> {
    inner: E,
    exports: Arc<Exports>,
}

impl<E: SpanExporter> SpanExporter for CheckedExporter<E> {
    async fn export(&self, mut batch: Vec<SpanData>) -> OTelSdkResult {
        if self.exports.next.load(Ordering::SeqCst) == 0 {
            return Ok(());
        }
        let mut acknowledged = 0;
        for span in &mut batch {
            for attribute in &span.attributes {
                if attribute.key.as_str() == "d6.record_id" {
                    if let opentelemetry::Value::I64(serial) = attribute.value {
                        acknowledged = acknowledged.max(serial as u64);
                    }
                }
            }
            // SDK spans remain parents, but unknown fields and log/error text
            // are not an authority to export provider configuration or secrets.
            span.attributes.retain(|attribute| {
                attribute.key.as_str().starts_with("gen_ai.")
                    || matches!(
                        attribute.key.as_str(),
                        "d6.record_id"
                            | "d6.data"
                            | "d6.stage"
                            | "gen_ai.operation.name"
                            | "gen_ai.system_instructions"
                            | "gen_ai.input.messages"
                            | "gen_ai.output.messages"
                            | "gen_ai.tool.definitions"
                    )
            });
            span.events = Default::default();
            if matches!(span.status, opentelemetry::trace::Status::Error { .. }) {
                span.status = opentelemetry::trace::Status::error("operation failed");
            }
        }
        let name = self.exports.record_name(acknowledged);
        if let Err(error) = self.inner.export(batch).await {
            let category = match error {
                OTelSdkError::Timeout(_) => "exporter_timeout",
                OTelSdkError::AlreadyShutdown => "exporter_already_shutdown",
                OTelSdkError::InternalFailure(_) => "exporter_failure",
            };
            self.exports.fail(category, name);
            return Err(OTelSdkError::InternalFailure(
                "trace exporter failed".into(),
            ));
        }
        self.exports
            .acknowledged
            .fetch_max(acknowledged, Ordering::SeqCst);
        Ok(())
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.inner.set_resource(resource);
    }
    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }
}

#[cfg(test)]
mod tests;
