use super::*;
use oi_kit_provider_types::conversation::{
    message::{ErrorContent, MessageErrorKind, SystemNotificationContent, SystemNotificationType},
    token_usage::{ProviderUsage, Usage},
};
use rmcp::model::{CallToolRequestParams, CallToolResult, ErrorData};
use serde_json::json;

fn call(name: &str, value: serde_json::Value) -> CallToolRequestParams {
    CallToolRequestParams::new(name.to_owned()).with_arguments(value.as_object().unwrap().clone())
}

fn completed_report() -> RunReport {
    RunReport {
        stop: StopReason::Completed,
        history: Vec::new(),
        usage: vec![RoundUsage {
            latest: None,
            stream_completed: true,
        }],
        tool_requests: 0,
        successful_tools: 0,
        rejected_tools: 0,
        repeated_calls: 0,
        scenario_matches: 0,
    }
}

#[test]
fn start_explains_scenario_protocol_and_application_bounds() {
    let text = start_text();
    assert!(text.contains(&agent_loop::question()));
    assert!(text.contains("no trades or personalized recommendations"));
    assert!(text.contains("not a realized-loss guarantee"));
    assert!(
        text.contains("4 inference calls; 8 aggregate tool requests; 120 seconds; max_tokens=2048")
    );
    assert!(text.contains("64 KiB text/thinking; 256 KiB serialized SDK data; 2048 stream items"));
    assert!(text.contains("not raw HTTP ingress limits"));
    assert!(text.contains("remote inference may continue"));
    assert!(text.contains("Protocol | system instruction"));
    assert!(text.contains("maximum_planned_loss"));
    assert!(text.contains("\"additionalProperties\": false"));
    assert!(!text.contains('\x1b'));
}

#[test]
fn history_is_a_logical_role_and_block_preview_not_a_payload_dump() {
    let history = vec![
        Message::user().with_text("user-payload-not-repeated"),
        Message::assistant()
            .with_thinking("secret-reasoning", "secret-signature")
            .with_tool_request(
                "req-17",
                Ok(call("maximum_planned_loss", json!({"share_count": 200}))),
            ),
        Message::user().with_tool_response(
            "req-17",
            Ok(CallToolResult::success(vec![ContentBlock::text("$100.00")])),
        ),
    ];
    let text = event_text(Event::Inference {
        round: 2,
        history: &history,
    });
    for expected in [
        "Inference 2/4",
        "NOT an HTTP payload",
        "SDK role=user; logical actor=user",
        "SDK role=assistant; logical actor=assistant",
        "SDK role=user; logical actor=tool",
        "block 1: thinking",
        "tool_request id=\"req-17\" name=\"maximum_planned_loss\"",
        "tool_result id=\"req-17\"",
    ] {
        assert!(text.contains(expected), "missing {expected}");
    }
    for hidden in [
        "secret-reasoning",
        "secret-signature",
        "user-payload-not-repeated",
        "$100.00",
    ] {
        assert!(!text.contains(hidden));
    }
}

#[test]
fn reconstructed_response_shows_every_text_and_tool_request_with_pretty_json() {
    let messages = vec![Message::assistant()
        .with_text("First explanation.")
        .with_tool_request(
            "actual-call-A",
            Ok(call(
                "maximum_planned_loss",
                json!({"entry_price":"51.20", "share_count":200}),
            )),
        )
        .with_text("Second explanation.")
        .with_tool_request(
            "actual-call-B",
            Ok(call("unknown_tool", json!({"why": "test"}))),
        )];
    let text = event_text(Event::Response {
        messages: &messages,
        final_answer: false,
        checked: true,
    });
    for expected in [
        "checked response; not a final answer",
        "First explanation.",
        "Second explanation.",
        "id=\"actual-call-A\"",
        "id=\"actual-call-B\"",
        "name=\"maximum_planned_loss\"",
        "name=\"unknown_tool\"",
        "    | {\n",
        "    |   \"share_count\": 200",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    assert!(!text.contains('\x1b'));
}

#[test]
fn unchecked_response_cannot_be_labelled_a_final_answer_or_executable() {
    let messages = [Message::assistant().with_text("Partial prose")];
    let text = event_text(Event::Response {
        messages: &messages,
        final_answer: true,
        checked: false,
    });
    assert!(text.contains("UNCHECKED / INCOMPLETE OR REJECTED; NOT a final answer"));
    assert!(text.contains("no tools dispatched from this response"));
    assert!(text.contains("    | Partial prose"));
    assert!(!text.contains("checked ordinary answer"));
}

#[test]
fn hidden_blocks_metadata_and_provider_debug_never_leak() {
    let mut message = Message::assistant()
        .with_text("Visible prose")
        .with_thinking("hidden-reasoning", "hidden-signature")
        .with_redacted_thinking("hidden-redacted")
        .with_image("hidden-image", "hidden-image-type")
        .with_document(
            "hidden-document",
            "hidden-document-type",
            Some("hidden-filename".into()),
        )
        .with_content(MessageContentBlock::SystemNotification(
            SystemNotificationContent {
                notification_type: SystemNotificationType::ThinkingMessage,
                msg: "hidden-notification".into(),
                data: Some(json!({"secret": "hidden-notification-data"})),
            },
        ))
        .with_content(MessageContentBlock::Error(ErrorContent {
            kind: MessageErrorKind::Authentication,
            message: "hidden-provider-error".into(),
        }))
        .with_tool_request_with_metadata(
            "visible-call",
            Ok(call("visible-tool", json!({}))),
            Some(
                &json!({"secret":"hidden-tool-metadata"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
            Some(json!("hidden-tool-meta")),
        );
    message.id = Some("hidden-provider-message-id".into());
    message
        .metadata
        .operation_logs
        .push("hidden-debug-log".into());
    let messages = [message];
    let response = event_text(Event::Response {
        messages: &messages,
        final_answer: false,
        checked: true,
    });
    let history = event_text(Event::Inference {
        round: 1,
        history: &messages,
    });
    for text in [response, history] {
        assert!(!text.contains("hidden-"), "{text}");
        for kind in [
            "thinking",
            "redacted_thinking",
            "image",
            "document",
            "system_notification",
            "provider_error",
        ] {
            assert!(text.contains(kind));
        }
    }
}

#[test]
fn unparseable_request_shows_correlation_without_provider_error_details() {
    let messages = [Message::assistant().with_tool_request(
        "bad-call",
        Err(ErrorData::invalid_params(
            "hidden-parser-debug",
            Some(json!("hidden-error-data")),
        )),
    )];
    let text = event_text(Event::Response {
        messages: &messages,
        final_answer: false,
        checked: true,
    });
    assert!(text.contains("id=\"bad-call\""));
    assert!(text.contains("name/arguments unavailable"));
    assert!(!text.contains("hidden-"));
}

#[test]
fn results_show_actual_correlated_id_and_success_or_rejection() {
    let request = ToolRequest {
        id: "correlation-9".into(),
        tool_call: Ok(call("maximum_planned_loss", json!({}))),
        metadata: None,
        tool_meta: None,
    };
    for (result, expected) in [
        (
            Ok(CallToolResult::success(vec![ContentBlock::text("$100.00")])),
            "status=success",
        ),
        (
            Err(ErrorData::invalid_params("invalid share_count", None)),
            "status=rejected",
        ),
    ] {
        let response = Message::user().with_tool_response("correlation-9", result);
        let text = event_text(Event::ToolResult {
            request: &request,
            response: &response,
        });
        assert!(text.contains("request id=\"correlation-9\""));
        assert!(text.contains("tool_result id=\"correlation-9\""));
        assert!(text.contains("SDK carrier role=user; logical actor=tool"));
        assert!(text.contains(expected));
        assert!(text.contains("$100.00") || text.contains("invalid share_count"));
    }
}

#[test]
fn payloads_escape_terminal_controls_and_cannot_forge_application_lines() {
    let raw = "id\"\n\x1b[31m\r\t\x08\u{009b}\u{202e}\u{e0001}";
    let encoded = quoted(raw);
    assert_eq!(serde_json::from_str::<String>(&encoded).unwrap(), raw);
    assert!(!encoded.chars().any(char::is_control));
    let messages = [Message::assistant()
        .with_text("ordinary\nApplication | forged\r\x1b[2J\u{009b}\u{202e}")
        .with_tool_request(raw, Ok(call(raw, json!({"value":raw}))))];
    let text = event_text(Event::Response {
        messages: &messages,
        final_answer: true,
        checked: true,
    });
    assert!(text.contains("\n    | Application | forged\\u000d\\u001b[2J\\u009b\\u202e"));
    assert!(!text.contains("\nApplication | forged"));
    assert!(!text.chars().any(|ch| ch.is_control() && ch != '\n'));
    assert!(!text.contains('\u{202e}'));
    assert!(text.contains(&format!("id={encoded}")));
}

#[test]
fn usage_keeps_unknowns_and_ignores_provider_identity_debug_and_additional_data() {
    let mut snapshot = ProviderUsage::new(
        "hidden-model".into(),
        Usage {
            input_tokens: Some(19),
            output_tokens: None,
            total_tokens: None,
            ..Usage::default()
        },
    );
    snapshot.request_id = Some("hidden-provider-request-id".into());
    snapshot.response_id = Some("hidden-provider-response-id".into());
    snapshot.additional_data = Some(
        json!({"secret":"hidden-extra-data"})
            .as_object()
            .unwrap()
            .clone(),
    );
    snapshot.finish_reasons = Some(vec!["hidden-finish-reason".into()]);
    let round = RoundUsage {
        latest: Some(snapshot),
        stream_completed: false,
    };
    assert_eq!(usage_text(&round), "input=19 output=unknown total=unknown tokens (partial telemetry; unreceived usage unknown)");
    assert_eq!(
        usage_text(&RoundUsage {
            latest: None,
            stream_completed: true
        }),
        "input=unknown output=unknown total=unknown tokens"
    );
}

#[test]
fn report_counts_repeats_and_scenario_matches_without_implying_quality() {
    let mut report = completed_report();
    let no_tool = report_text(&report);
    assert!(no_tool.contains("No tool requests; no successful tool roundtrip demonstrated"));
    assert!(no_tool.contains("input=unknown output=unknown total=unknown"));
    report.tool_requests = 3;
    report.successful_tools = 2;
    report.rejected_tools = 1;
    report.repeated_calls = 1;
    report.scenario_matches = 2;
    let text = report_text(&report);
    assert!(text.contains(
        "tool requests: 3; successful: 2; rejected: 1; repeated calls: 1; scenario matches: 2"
    ));
    assert!(text.contains("not teaching quality or unique calculations"));
    assert!(text.contains("snapshots are not summed"));
    assert!(!text.contains("No tool requests"));
}

#[test]
fn failure_summary_defers_to_main_and_never_duplicates_raw_fatal_detail() {
    let mut report = completed_report();
    report.stop = StopReason::Failed("hidden-fatal-detail\x1b[31m".into());
    let text = report_text(&report);
    assert!(text.contains("failed; see process diagnostic"));
    assert!(!text.contains("hidden-fatal-detail"));
    assert!(!text.contains('\x1b'));
}
