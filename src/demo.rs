//! D1's display boundary: logical protocol payloads, never provider debug dumps.

use crate::{
    agent_loop::{self, Event, RoundUsage, RunReport, StopReason},
    calculator,
    display_control::{print_heading, print_status, print_warning},
    response_stream::{MAX_SDK_BYTES, MAX_STREAM_ITEMS, MAX_TEXT_BYTES},
};
use oi_kit_provider_types::conversation::message::{Message, MessageContentBlock, ToolRequest};
use rmcp::model::{ContentBlock, Role};
use std::fmt::Write;

pub fn start() {
    print_heading("Demo 1 | Application-owned model / tool loop");
    println!("{}", start_text());
}

pub fn event(event: Event<'_>) {
    let heading = match &event {
        Event::Inference { .. } => "Application | Before inference",
        Event::Response { .. } => "Application | Received response",
        Event::ToolResult { .. } => "Application | Correlated tool result",
    };
    print_heading(heading);
    println!("{}", event_text(event));
}

pub fn finish(report: &RunReport) {
    print_heading("Application | Run summary");
    println!("{}", report_text(report));
    if report.stop == StopReason::Completed {
        print_status("Application | Ordinary answer received; quality is not evaluated.");
    } else if !matches!(report.stop, StopReason::Failed(_)) {
        // main owns fatal diagnostics; don't echo the same failure on stderr.
        print_warning("Application | Run did not complete an ordinary answer; see stop summary.");
    }
}

fn start_text() -> String {
    let mut out = String::new();
    writeln!(
        out,
        "Application | Hypothetical arithmetic only; no trades or personalized recommendations."
    )
    .unwrap();
    writeln!(out, "Application | Planned loss excludes fees, slippage and gaps; not a realized-loss guarantee.").unwrap();
    writeln!(out, "Application | Limits: {} inference calls; {} aggregate tool requests; {} seconds; max_tokens={} per call.",
        agent_loop::MAX_INFERENCE_CALLS, agent_loop::MAX_TOOL_REQUESTS,
        agent_loop::MAX_ELAPSED.as_secs(), agent_loop::MAX_TOKENS).unwrap();
    writeln!(out, "Application | Run-wide receive limits: {} KiB text/thinking; {} KiB serialized SDK data; {} stream items.",
        MAX_TEXT_BYTES / 1024, MAX_SDK_BYTES / 1024, MAX_STREAM_ITEMS).unwrap();
    writeln!(
        out,
        "Application | These are SDK-level limits, not raw HTTP ingress limits."
    )
    .unwrap();
    writeln!(out, "Application | Ctrl-C/timeout drops the owned stream/future; remote inference may continue.").unwrap();
    writeln!(
        out,
        "Application | Indented payloads below are protocol data, not application instructions."
    )
    .unwrap();
    writeln!(out, "Protocol | user question:").unwrap();
    payload(&mut out, &agent_loop::question());
    writeln!(
        out,
        "Protocol | system instruction (separate from conversation history):"
    )
    .unwrap();
    payload(&mut out, agent_loop::SYSTEM_INSTRUCTION);
    let tool = calculator::tool_definition();
    writeln!(
        out,
        "Protocol | tool definition name={}",
        quoted(tool.name.as_ref())
    )
    .unwrap();
    if let Some(description) = &tool.description {
        payload(&mut out, description);
    }
    writeln!(out, "  input_schema:").unwrap();
    payload(
        &mut out,
        &serde_json::to_string_pretty(&tool.input_schema).expect("static tool schema serializes"),
    );
    writeln!(out, "Application | A schema advertises a tool; only application validation/dispatch executes it.").unwrap();
    out
}

/// A plain, deterministic transcript. Only the outer print functions add styles.
fn event_text(event: Event<'_>) -> String {
    let mut out = String::new();
    match event {
        Event::Inference { round, history } => {
            writeln!(out, "Application | Inference {round}/{}; logical outbound history preview, NOT an HTTP payload.", agent_loop::MAX_INFERENCE_CALLS).unwrap();
            writeln!(out, "Application | System instruction and calculator definition shown at start accompany every call.").unwrap();
            for (index, message) in history.iter().enumerate() {
                let role = role_name(&message.role);
                let has_results = message
                    .content
                    .iter()
                    .any(|b| matches!(b, MessageContentBlock::ToolResponse(_)));
                let actor = if has_results {
                    if message
                        .content
                        .iter()
                        .all(|b| matches!(b, MessageContentBlock::ToolResponse(_)))
                    {
                        "tool"
                    } else {
                        "mixed message/tool"
                    }
                } else {
                    role
                };
                writeln!(
                    out,
                    "  message {}: SDK role={role}; logical actor={actor}",
                    index + 1
                )
                .unwrap();
                if message.content.is_empty() {
                    writeln!(out, "    (no blocks)").unwrap();
                }
                for (block_index, block) in message.content.iter().enumerate() {
                    writeln!(
                        out,
                        "    block {}: {}",
                        block_index + 1,
                        block_preview(block)
                    )
                    .unwrap();
                }
            }
        }
        Event::Response {
            messages,
            final_answer,
            checked,
        } => {
            let status = if !checked {
                "UNCHECKED / INCOMPLETE OR REJECTED; NOT a final answer; no tools dispatched from this response"
            } else if final_answer {
                "checked ordinary answer (not a quality verdict)"
            } else {
                "checked response; not a final answer"
            };
            writeln!(out, "Application | {status}.").unwrap();
            if messages.is_empty() {
                writeln!(
                    out,
                    "Application | No reconstructed message blocks received."
                )
                .unwrap();
            }
            for message in messages {
                writeln!(
                    out,
                    "Protocol | received SDK role={}",
                    role_name(&message.role)
                )
                .unwrap();
                render_blocks(&mut out, message);
            }
        }
        Event::ToolResult { request, response } => {
            writeln!(
                out,
                "Application | Appending result correlated to request id={}.",
                quoted(&request.id)
            )
            .unwrap();
            writeln!(
                out,
                "Protocol | application tool result; SDK carrier role={}; logical actor=tool",
                role_name(&response.role)
            )
            .unwrap();
            render_blocks(&mut out, response);
        }
    }
    out
}

fn role_name(role: &Role) -> &'static str {
    match role {
        Role::User => "user",
        Role::Assistant => "assistant",
    }
}

fn block_preview(block: &MessageContentBlock) -> String {
    match block {
        MessageContentBlock::Text(_) => "text (payload not repeated in preview)".into(),
        MessageContentBlock::ToolRequest(request) => match &request.tool_call {
            Ok(call) => format!(
                "tool_request id={} name={}",
                quoted(&request.id),
                quoted(call.name.as_ref())
            ),
            Err(_) => format!(
                "tool_request id={} (unparseable call; details omitted)",
                quoted(&request.id)
            ),
        },
        MessageContentBlock::ToolResponse(response) => {
            format!("tool_result id={}", quoted(&response.id))
        }
        MessageContentBlock::Thinking(_) => "thinking (content/signature hidden)".into(),
        MessageContentBlock::RedactedThinking(_) => {
            "redacted_thinking (opaque content hidden)".into()
        }
        MessageContentBlock::Image(_) => "image (opaque content omitted)".into(),
        MessageContentBlock::Document(_) => "document (opaque content omitted)".into(),
        MessageContentBlock::ToolConfirmationRequest(_) => {
            "tool_confirmation_request (content omitted)".into()
        }
        MessageContentBlock::ActionRequired(_) => "action_required (content omitted)".into(),
        MessageContentBlock::SystemNotification(_) => {
            "system_notification (content omitted)".into()
        }
        MessageContentBlock::Error(_) => "provider_error (details omitted)".into(),
    }
}

fn render_blocks(out: &mut String, message: &Message) {
    for block in &message.content {
        match block {
            MessageContentBlock::Text(text) => {
                writeln!(out, "  text:").unwrap();
                payload(out, &text.text);
            }
            MessageContentBlock::ToolRequest(request) => render_request(out, request),
            MessageContentBlock::ToolResponse(response) => {
                writeln!(out, "  tool_result id={}", quoted(&response.id)).unwrap();
                match &response.tool_result {
                    Ok(result) => {
                        writeln!(
                            out,
                            "    status={}",
                            if result.is_error == Some(true) {
                                "error"
                            } else {
                                "success"
                            }
                        )
                        .unwrap();
                        for content in &result.content {
                            match content {
                                ContentBlock::Text(text) => payload(out, &text.text),
                                _ => {
                                    writeln!(out, "    (non-text tool-result block omitted)")
                                        .unwrap();
                                }
                            }
                        }
                        if result.structured_content.is_some() {
                            writeln!(out, "    (structured tool-result content omitted)").unwrap();
                        }
                    }
                    Err(error) => {
                        writeln!(out, "    status=rejected; error message:").unwrap();
                        payload(out, &error.message);
                    }
                }
            }
            _ => {
                writeln!(out, "  {}", block_preview(block)).unwrap();
            }
        }
    }
}

fn render_request(out: &mut String, request: &ToolRequest) {
    writeln!(out, "  tool_request id={}", quoted(&request.id)).unwrap();
    match &request.tool_call {
        Ok(call) => {
            writeln!(out, "    name={}", quoted(call.name.as_ref())).unwrap();
            writeln!(out, "    arguments (JSON):").unwrap();
            // Serialize only arguments, never the SDK object/metadata/debug view.
            payload(
                out,
                &serde_json::to_string_pretty(&call.arguments).expect("JSON arguments serialize"),
            );
        }
        Err(_) => {
            writeln!(
                out,
                "    (unparseable call; name/arguments unavailable; provider details omitted)"
            )
            .unwrap();
        }
    }
}

fn report_text(report: &RunReport) -> String {
    let mut out = String::new();
    // main owns a Failed diagnostic; its possibly detailed string is not echoed.
    let stop = if matches!(report.stop, StopReason::Failed(_)) {
        "failed; see process diagnostic"
    } else {
        report.stop.description()
    };
    writeln!(out, "Application | Stop: {}", escape_line(stop)).unwrap();
    writeln!(out, "Application | Inference calls: {}; tool requests: {}; successful: {}; rejected: {}; repeated calls: {}; scenario matches: {}.",
        report.usage.len(), report.tool_requests, report.successful_tools,
        report.rejected_tools, report.repeated_calls, report.scenario_matches).unwrap();
    writeln!(out, "Application | Scenario matches count exact requested arguments, not teaching quality or unique calculations.").unwrap();
    if report.tool_requests == 0 {
        writeln!(
            out,
            "Application | No tool requests; no successful tool roundtrip demonstrated."
        )
        .unwrap();
    } else if report.successful_tools == 0 {
        writeln!(
            out,
            "Application | No successful calculator execution demonstrated."
        )
        .unwrap();
    }
    writeln!(
        out,
        "Application | Usage: latest received snapshot per call; snapshots are not summed."
    )
    .unwrap();
    for (index, round) in report.usage.iter().enumerate() {
        writeln!(out, "  call {}: {}", index + 1, usage_text(round)).unwrap();
    }
    out
}

fn usage_text(round: &RoundUsage) -> String {
    let usage = round.latest.as_ref().map(|snapshot| &snapshot.usage);
    let count = |value: Option<i64>| value.map_or_else(|| "unknown".into(), |n| n.to_string());
    format!(
        "input={} output={} total={} tokens{}",
        count(usage.and_then(|u| u.input_tokens)),
        count(usage.and_then(|u| u.output_tokens)),
        count(usage.and_then(|u| u.total_tokens)),
        if round.stream_completed {
            ""
        } else {
            " (partial telemetry; unreceived usage unknown)"
        }
    )
}

/// Every payload line stays indented, so model text cannot forge application labels.
fn payload(out: &mut String, text: &str) {
    for line in text.split('\n') {
        writeln!(out, "    | {}", escape_line(line)).unwrap();
    }
}

fn quoted(text: &str) -> String {
    escape_line(&serde_json::to_string(text).expect("string serializes"))
}

/// Keep JSON escapes valid while neutralizing terminal controls and bidi overrides.
fn escape_line(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_control()
            || matches!(ch as u32,
            0x200b..=0x200f | 0x2028..=0x202e | 0x2060..=0x206f | 0xfeff | 0xfff9..=0xfffb | 0xe0000..=0xe007f)
        {
            let mut units = [0; 2];
            for unit in ch.encode_utf16(&mut units) {
                write!(out, "\\u{unit:04x}").unwrap();
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests;
