//! Demo 1: the application, not an agent runtime, owns the model/tool loop.

use crate::{
    calculator,
    response_stream::{ReceivedBudget, Response},
};
use oi_kit_provider_types::{
    base::Provider,
    conversation::{
        message::{Message, MessageContentBlock, ToolRequest},
        token_usage::ProviderUsage,
    },
    model::ModelConfig,
};
use rmcp::model::{CallToolRequestParams, ErrorData, Role};
use std::{collections::HashSet, future::Future, io, time::Duration};
use tokio::time::Instant;

/// Talk tweak: change only this to 100, run again, then restore 200.
pub const SHARE_COUNT: u32 = 200;
pub const MAX_INFERENCE_CALLS: usize = 4;
pub const MAX_TOOL_REQUESTS: usize = 8;
pub const MAX_ELAPSED: Duration = Duration::from_secs(120);
pub const MAX_TOKENS: i32 = 2048;
pub const SYSTEM_INSTRUCTION: &str = "You are an educational day-trading teaching assistant. \
For the supplied hypothetical position, use maximum_planned_loss, then explain the returned \
planned loss concisely. Explain that it excludes fees, slippage and gaps and is not a guarantee \
of execution or realized loss. Never claim to place, modify or cancel a trade, or give \
personalized financial recommendations.";

pub fn question() -> String {
    format!(
        "A hypothetical long stock position enters at $51.20, uses a stop at $50.70, \
and has {SHARE_COUNT} shares. What is the maximum planned loss?"
    )
}

#[derive(Debug, PartialEq, Eq)]
pub enum StopReason {
    Completed,
    InferenceLimit,
    ToolLimit,
    Deadline,
    Cancelled,
    Failed(String),
}

impl StopReason {
    pub fn description(&self) -> &str {
        match self {
            Self::Completed => "ordinary answer completed (not a teaching-quality verdict)",
            Self::InferenceLimit => "inference-call limit reached; no closing call was made",
            Self::ToolLimit => "tool-request limit reached; no closing call was made",
            Self::Deadline => "120-second deadline reached; owned request/stream dropped",
            Self::Cancelled => "cancelled; owned request/stream dropped",
            Self::Failed(reason) => reason,
        }
    }
}

pub struct RoundUsage {
    pub latest: Option<ProviderUsage>,
    /// False means received telemetry is partial; unreceived usage is unknown.
    pub stream_completed: bool,
}

pub struct RunReport {
    pub stop: StopReason,
    pub history: Vec<Message>,
    pub usage: Vec<RoundUsage>,
    pub tool_requests: usize,
    pub successful_tools: usize,
    pub rejected_tools: usize,
    pub repeated_calls: usize,
    pub scenario_matches: usize,
}

/// Borrowed display events do not own or mutate conversation state.
pub enum Event<'a> {
    Inference {
        round: usize,
        history: &'a [Message],
    },
    Response {
        messages: &'a [Message],
        final_answer: bool,
        checked: bool,
    },
    ToolResult {
        request: &'a ToolRequest,
        response: &'a Message,
    },
}

#[derive(Clone, Copy)]
struct Limits {
    rounds: usize,
    tools: usize,
    elapsed: Duration,
}

/// Cancellation is an owned future (normally Ctrl-C); no detached worker runs.
pub async fn run_demo(
    provider: &dyn Provider,
    model: &ModelConfig,
    cancel: impl Future<Output = io::Result<()>>,
    display: impl FnMut(Event<'_>),
) -> RunReport {
    run_loop(
        provider,
        model,
        cancel,
        display,
        Limits {
            rounds: MAX_INFERENCE_CALLS,
            tools: MAX_TOOL_REQUESTS,
            elapsed: MAX_ELAPSED,
        },
    )
    .await
}

async fn run_loop(
    provider: &dyn Provider,
    model: &ModelConfig,
    cancel: impl Future<Output = io::Result<()>>,
    mut display: impl FnMut(Event<'_>),
    limits: Limits,
) -> RunReport {
    let mut report = RunReport {
        stop: StopReason::InferenceLimit,
        history: vec![Message::user().with_text(question())],
        usage: Vec::new(),
        tool_requests: 0,
        successful_tools: 0,
        rejected_tools: 0,
        repeated_calls: 0,
        scenario_matches: 0,
    };
    // Arbitrary caller-supplied request params could override the token setting.
    if model
        .request_params
        .as_ref()
        .is_some_and(|params| !params.is_empty())
    {
        report.stop = failed("D1 does not accept model request-parameter overrides");
        return report;
    }
    let model = model.clone().with_max_tokens(Some(MAX_TOKENS));
    let tools = [calculator::tool_definition()];
    let deadline = Instant::now() + limits.elapsed;
    let mut received = ReceivedBudget::default();
    let mut seen_ids = HashSet::new();
    let mut previous_calls: Vec<CallToolRequestParams> = Vec::new();
    tokio::pin!(cancel);

    for round in 1..=limits.rounds {
        // Application-controlled inference. Check stops before even creating it.
        let stopped = tokio::select! {
            biased;
            signal = &mut cancel => Some(signal_stop(signal)),
            _ = tokio::time::sleep_until(deadline) => Some(StopReason::Deadline),
            _ = std::future::ready(()) => None,
        };
        if let Some(stop) = stopped {
            report.stop = stop;
            break;
        }
        if report.tool_requests >= limits.tools {
            report.stop = StopReason::ToolLimit;
            break;
        }
        if let Some(reason) = received.exhausted() {
            report.stop = failed(reason);
            break;
        }
        display(Event::Inference {
            round,
            history: &report.history,
        });
        let mut response = Response::new(round);
        let receive = async {
            let stream = provider
                .stream(&model, SYSTEM_INSTRUCTION, &report.history, &tools)
                .await
                .map_err(|_| "provider request failed".to_string())?;
            response.receive(stream, &mut received).await
        };
        let outcome = tokio::select! {
            biased;
            signal = &mut cancel => Err(signal_stop(signal)),
            _ = tokio::time::sleep_until(deadline) => Err(StopReason::Deadline),
            result = receive => result.map_err(StopReason::Failed),
        };
        report.usage.push(RoundUsage {
            latest: response.usage.clone(),
            stream_completed: outcome.is_ok(),
        });
        let observed_requests = response
            .conversation
            .messages()
            .iter()
            .flat_map(|message| &message.content)
            .filter(|block| block.as_tool_request().is_some())
            .count();
        report.tool_requests += observed_requests;
        // Full receipt and an explicit terminal status are both required.
        let checked = outcome.and_then(|()| response.check_finished().map_err(failed));
        if let Err(stop) = checked {
            display(Event::Response {
                messages: response.conversation.messages(),
                final_answer: false,
                checked: false,
            });
            report.stop = stop;
            break; // Nothing from an incomplete/failed/over-limit stream executes.
        }

        // Inspect EVERY block, retaining the complete assistant response. Do not
        // confuse model text, thinking or schemas with permission to execute.
        let messages = response.conversation.messages();
        let inspected = inspect(messages, &mut seen_ids);
        let requests = match inspected {
            Ok(requests) => requests,
            Err(reason) => {
                display(Event::Response {
                    messages,
                    final_answer: false,
                    checked: false,
                });
                report.stop = failed(reason);
                break;
            }
        };
        let has_text = messages
            .iter()
            .flat_map(|m| &m.content)
            .any(|block| block.as_text().is_some_and(|text| !text.trim().is_empty()));
        let expects_tools = response
            .usage
            .as_ref()
            .and_then(|usage| usage.finish_reasons.as_ref())
            .is_some_and(|reasons| {
                reasons
                    .iter()
                    .any(|reason| matches!(reason.as_str(), "tool_calls" | "tool_use"))
            });
        if requests.is_empty() && (!has_text || expects_tools) {
            display(Event::Response {
                messages,
                final_answer: false,
                checked: false,
            });
            report.stop = failed(if expects_tools {
                "tool finish status without a tool request"
            } else {
                "empty/non-text answer; no ordinary completion"
            });
            break;
        }
        display(Event::Response {
            messages,
            final_answer: requests.is_empty(),
            checked: true,
        });
        report.history.extend(messages.iter().cloned());
        if requests.is_empty() {
            report.stop = StopReason::Completed;
            break;
        }

        // Validate IDs for the ENTIRE batch before dispatching even its first
        // request. Over-budget batches get errors for every ID, no execution.
        let over_budget = report.tool_requests > limits.tools;
        for request in requests {
            // Calculator is synchronous and bounded, but cancellation/deadline
            // still wins between calls. No asynchronous tool worker is spawned.
            let stopped = tokio::select! {
                biased;
                signal = &mut cancel => Some(signal_stop(signal)),
                _ = tokio::time::sleep_until(deadline) => Some(StopReason::Deadline),
                _ = std::future::ready(()) => None,
            };
            if let Some(stop) = stopped {
                report.stop = stop;
                return report;
            }
            if let Ok(call) = &request.tool_call {
                if previous_calls.contains(call) {
                    report.repeated_calls += 1;
                }
                previous_calls.push(call.clone());
                if matches_scenario(call) {
                    report.scenario_matches += 1;
                }
            }
            let result = if over_budget {
                Err(ErrorData::invalid_params(
                    "aggregate request limit exceeded; this batch was not executed",
                    None,
                ))
            } else if request.tool_call.is_err() {
                // SDK parse diagnostics may embed raw malformed payloads. Return
                // a useful correlated error, not a provider/internal debug dump.
                Err(ErrorData::invalid_params(
                    "tool arguments could not be parsed; send an object matching the advertised schema",
                    None,
                ))
            } else {
                // EXECUTION BOUNDARY: parse, allowlist, strict shape/domain,
                // checked exact-decimal arithmetic live in the retained adapter.
                calculator::execute_allowed_tool(&request.tool_call)
            };
            if result.is_ok() {
                report.successful_tools += 1;
            } else {
                report.rejected_tools += 1;
            }
            let mut reply = Message::user();
            reply.add_tool_response_with_metadata(
                request.id.clone(),
                result,
                request.metadata.as_ref(),
            );
            display(Event::ToolResult {
                request,
                response: &reply,
            });
            report.history.push(reply); // Original correlation ID, never message ID/name.
        }
        if over_budget || report.tool_requests >= limits.tools {
            report.stop = StopReason::ToolLimit;
            break;
        }
        // Repeat with complete history only while the for-loop has budget.
        // A fourth-call ordinary answer above still counts as completion.
    }
    report
}

fn inspect<'a>(
    messages: &'a [Message],
    seen: &mut HashSet<String>,
) -> Result<Vec<&'a ToolRequest>, &'static str> {
    let mut requests = Vec::new();
    for message in messages {
        if message.role != Role::Assistant {
            return Err("provider returned a non-assistant message");
        }
        for block in &message.content {
            match block {
                MessageContentBlock::ToolRequest(request) => {
                    if request.id.trim().is_empty() || !seen.insert(request.id.clone()) {
                        return Err(
                            "empty or duplicate tool request ID; no dispatch from this response",
                        );
                    }
                    if request.was_executed_externally() {
                        return Err("externally executed tool is outside D1's execution boundary");
                    }
                    requests.push(request);
                }
                MessageContentBlock::Error(_)
                | MessageContentBlock::ActionRequired(_)
                | MessageContentBlock::ToolConfirmationRequest(_)
                | MessageContentBlock::ToolResponse(_) => {
                    return Err("unexpected provider error/control/result block; no dispatch from this response");
                }
                _ => {} // Text, images, documents, reasoning, notifications stay in history.
            }
        }
    }
    Ok(requests)
}

fn matches_scenario(call: &CallToolRequestParams) -> bool {
    call.name.as_ref() == calculator::TOOL_NAME
        && call.arguments.as_ref().is_some_and(|arguments| {
            serde_json::Value::Object(arguments.clone())
                == serde_json::json!({
                    "entry_price":"51.20", "stop_price":"50.70", "share_count":SHARE_COUNT
                })
        })
}

fn signal_stop(signal: io::Result<()>) -> StopReason {
    match signal {
        Ok(()) => StopReason::Cancelled,
        Err(_) => failed("could not listen for Ctrl-C"),
    }
}

fn failed(reason: impl Into<String>) -> StopReason {
    StopReason::Failed(reason.into())
}

#[cfg(test)]
mod tests;
