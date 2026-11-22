use super::*;
use async_trait::async_trait;
use futures::{stream, Stream, StreamExt};
use oi_kit_provider_types::{
    base::MessageStream,
    conversation::{
        message::{ErrorContent, MessageErrorKind},
        token_usage::Usage,
    },
    errors::ProviderError,
};
use rmcp::model::Tool;
use serde_json::json;
use std::{
    collections::VecDeque,
    pin::Pin,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    task::{Context, Poll},
};

type Item = Result<(Option<Message>, Option<ProviderUsage>), ProviderError>;

enum Reply {
    Items(Vec<Item>),
    PendingSetup(Arc<AtomicBool>),
    PendingTail(Vec<Item>, Arc<AtomicBool>),
    Failure,
}

struct Script {
    replies: Mutex<VecDeque<Reply>>,
    histories: Mutex<Vec<Vec<Message>>>,
}
impl Script {
    fn new(replies: Vec<Reply>) -> Self {
        Self {
            replies: Mutex::new(replies.into()),
            histories: Mutex::new(Vec::new()),
        }
    }
    fn calls(&self) -> usize {
        self.histories.lock().unwrap().len()
    }
}

struct DropMark(Arc<AtomicBool>);
impl Drop for DropMark {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}
struct HeldStream {
    inner: MessageStream,
    _mark: DropMark,
}
impl Stream for HeldStream {
    type Item = Item;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Item>> {
        self.inner.as_mut().poll_next(cx)
    }
}

#[async_trait]
impl Provider for Script {
    fn get_name(&self) -> &str {
        "offline-script"
    }
    async fn stream(
        &self,
        model: &ModelConfig,
        system: &str,
        messages: &[Message],
        tools: &[Tool],
    ) -> Result<MessageStream, ProviderError> {
        assert_eq!(model.max_tokens, Some(2048));
        assert_eq!(system, SYSTEM_INSTRUCTION);
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, calculator::TOOL_NAME);
        self.histories.lock().unwrap().push(messages.to_vec());
        let reply = self
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected extra inference call");
        match reply {
            Reply::Items(items) => Ok(Box::pin(stream::iter(items))),
            Reply::Failure => Err(ProviderError::ExecutionError(
                "private provider debug".into(),
            )),
            Reply::PendingSetup(dropped) => {
                let _mark = DropMark(dropped);
                std::future::pending().await
            }
            Reply::PendingTail(items, dropped) => Ok(Box::pin(HeldStream {
                inner: Box::pin(stream::iter(items).chain(stream::pending())),
                _mark: DropMark(dropped),
            })),
        }
    }
}

fn usage(reason: &str) -> ProviderUsage {
    ProviderUsage::new("fixture".into(), Usage::new(Some(11), Some(7), Some(18)))
        .with_finish_reasons(vec![reason.into()])
}
fn complete(message: Message, reason: &str) -> Reply {
    Reply::Items(vec![Ok((Some(message), Some(usage(reason))))])
}
fn arguments() -> serde_json::Map<String, serde_json::Value> {
    json!({"entry_price":"51.20", "stop_price":"50.70", "share_count":SHARE_COUNT})
        .as_object()
        .unwrap()
        .clone()
}
fn call(id: &str) -> Message {
    Message::assistant().with_tool_request(
        id,
        Ok(CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(arguments())),
    )
}
fn answer() -> Reply {
    complete(Message::assistant().with_text("Educational answer"), "stop")
}
fn limits(rounds: usize, tools: usize) -> Limits {
    Limits {
        rounds,
        tools,
        elapsed: MAX_ELAPSED,
    }
}
async fn run(script: &Script, bounds: Limits) -> RunReport {
    run_loop(
        script,
        &ModelConfig::new("fixture"),
        std::future::pending(),
        |_| {},
        bounds,
    )
    .await
}
fn responses(
    report: &RunReport,
) -> Vec<&oi_kit_provider_types::conversation::message::ToolResponse> {
    report
        .history
        .iter()
        .flat_map(|m| &m.content)
        .filter_map(|b| b.as_tool_response())
        .collect()
}

#[tokio::test]
async fn roundtrip_preserves_complete_messages_correlation_metadata_and_history_order() {
    let meta = json!({"provider":"keep-me"}).as_object().unwrap().clone();
    let first = Message::assistant()
        .with_id("provider-message-id")
        .with_thinking("private reasoning", "signature")
        .with_text("Before tool")
        .with_tool_request_with_metadata(
            "original-tool-id",
            Ok(CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(arguments())),
            Some(&meta),
            Some(json!({"opaque":"retained"})),
        );
    let script = Script::new(vec![complete(first.clone(), "tool_calls"), answer()]);
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.stop, StopReason::Completed);
    assert_eq!(script.calls(), 2);
    assert_eq!(report.history[0].as_concat_text(), question());
    assert_eq!(report.history[1], first);
    assert_eq!(report.history[2].role, Role::User);
    let response = responses(&report)[0];
    assert_eq!(response.id, "original-tool-id");
    assert_eq!(response.metadata.as_ref(), Some(&meta));
    assert_eq!(
        response.tool_result.as_ref().unwrap().content[0]
            .as_text()
            .unwrap()
            .text,
        if SHARE_COUNT == 200 {
            "$100.00"
        } else {
            "$50.00"
        }
    );
    assert_eq!(script.histories.lock().unwrap()[1], report.history[..3]);
    assert_eq!(report.successful_tools, 1);
    assert_eq!(report.scenario_matches, 1);
    assert!(report
        .history
        .iter()
        .all(|m| !serde_json::to_string(m).unwrap().contains("\\u001b")));
}

#[tokio::test]
async fn actual_loop_handles_more_than_one_tool_round() {
    let script = Script::new(vec![
        complete(call("a"), "tool_calls"),
        complete(call("b"), "tool_calls"),
        answer(),
    ]);
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.stop, StopReason::Completed);
    assert_eq!(
        (
            script.calls(),
            report.successful_tools,
            report.repeated_calls
        ),
        (3, 2, 1)
    );
    assert_eq!(
        responses(&report)
            .iter()
            .map(|r| r.id.as_str())
            .collect::<Vec<_>>(),
        ["a", "b"]
    );
}

#[tokio::test]
async fn all_blocks_across_messages_are_inspected_and_answered_in_order() {
    let first = call("a")
        .with_text("between")
        .with_tool_request("b", Ok(CallToolRequestParams::new("unknown")));
    let second = call("c").with_id("second-message");
    let script = Script::new(vec![
        Reply::Items(vec![
            Ok((Some(first), None)),
            Ok((Some(second), Some(usage("tool_calls")))),
        ]),
        answer(),
    ]);
    let report = run(&script, limits(4, 8)).await;
    let results = responses(&report);
    assert_eq!(
        results.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["a", "b", "c"]
    );
    assert!(results[1].tool_result.is_err());
    assert_eq!(
        (
            report.tool_requests,
            report.successful_tools,
            report.rejected_tools
        ),
        (3, 2, 1)
    );
    assert_eq!(report.stop, StopReason::Completed);
}

#[tokio::test]
async fn invalid_unknown_and_unparseable_calls_get_correlated_errors_and_can_recover() {
    let message = Message::assistant()
        .with_tool_request(
            "unknown",
            Ok(CallToolRequestParams::new("place_order").with_arguments(arguments())),
        )
        .with_tool_request(
            "invalid",
            Ok(CallToolRequestParams::new(calculator::TOOL_NAME)
                .with_arguments(json!({"share_count":0}).as_object().unwrap().clone())),
        )
        .with_tool_request(
            "parse",
            Err(ErrorData::invalid_params("malformed JSON", None)),
        );
    let script = Script::new(vec![
        complete(message, "tool_calls"),
        complete(call("fixed"), "tool_calls"),
        answer(),
    ]);
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.stop, StopReason::Completed);
    let results = responses(&report);
    assert!(results[..3].iter().all(|r| r.tool_result.is_err()));
    assert_eq!(
        results.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["unknown", "invalid", "parse", "fixed"]
    );
    assert_eq!((report.successful_tools, report.rejected_tools), (1, 3));
}

#[tokio::test]
async fn ambiguous_ids_are_fatal_before_any_dispatch_in_batch() {
    for id in ["", " ", "a"] {
        let message = call("a").with_tool_request(
            id,
            Ok(CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(arguments())),
        );
        let script = Script::new(vec![complete(message, "tool_calls")]);
        let report = run(&script, limits(4, 8)).await;
        assert!(matches!(report.stop, StopReason::Failed(_)));
        assert_eq!(report.tool_requests, 2);
        assert_eq!(report.successful_tools, 0);
        assert!(responses(&report).is_empty());
        assert_eq!(script.calls(), 1);
    }
}

#[tokio::test]
async fn reusing_an_id_on_a_later_round_is_fatal_without_redispatch() {
    let script = Script::new(vec![
        complete(call("a"), "tool_calls"),
        complete(call("a"), "tool_calls"),
    ]);
    let report = run(&script, limits(4, 8)).await;
    assert!(matches!(report.stop, StopReason::Failed(_)));
    assert_eq!(
        (
            report.successful_tools,
            responses(&report).len(),
            script.calls()
        ),
        (1, 1, 2)
    );
}

#[tokio::test]
async fn no_tool_request_is_an_ordinary_answer_not_a_tool_roundtrip() {
    let script = Script::new(vec![answer()]);
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.stop, StopReason::Completed);
    assert_eq!((script.calls(), report.tool_requests), (1, 0));
    assert!(responses(&report).is_empty());
}

#[tokio::test]
async fn fourth_call_completion_wins_over_round_cap() {
    let script = Script::new(vec![
        complete(call("a"), "tool_calls"),
        complete(call("b"), "tool_calls"),
        complete(call("c"), "tool_calls"),
        answer(),
    ]);
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.stop, StopReason::Completed);
    assert_eq!(script.calls(), 4);
}

#[tokio::test]
async fn repeated_calls_stop_at_round_cap_without_extra_inference() {
    let script = Script::new(
        (0..4)
            .map(|n| complete(call(&format!("id-{n}")), "tool_calls"))
            .collect(),
    );
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.stop, StopReason::InferenceLimit);
    assert_eq!(
        (
            script.calls(),
            report.successful_tools,
            report.repeated_calls
        ),
        (4, 4, 3)
    );
}

#[tokio::test]
async fn exact_tool_cap_stops_without_an_extra_closing_call() {
    let message = call("a").with_tool_request(
        "b",
        Ok(CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(arguments())),
    );
    let script = Script::new(vec![complete(message, "tool_calls")]);
    let report = run(&script, limits(4, 2)).await;
    assert_eq!(report.stop, StopReason::ToolLimit);
    assert_eq!((script.calls(), report.successful_tools), (1, 2));
}

#[tokio::test]
async fn oversized_request_batch_is_rejected_whole_and_every_id_gets_an_error() {
    let script = Script::new(vec![
        complete(call("a"), "tool_calls"),
        complete(
            call("b").with_tool_request(
                "c",
                Ok(CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(arguments())),
            ),
            "tool_calls",
        ),
    ]);
    let report = run(&script, limits(4, 2)).await;
    assert_eq!(report.stop, StopReason::ToolLimit);
    assert_eq!(
        (
            report.successful_tools,
            report.rejected_tools,
            report.tool_requests
        ),
        (1, 2, 3)
    );
    let results = responses(&report);
    assert!(results[1..].iter().all(|r| r.tool_result.is_err()));
    assert_eq!(script.calls(), 2);
}

#[tokio::test]
async fn zero_rounds_or_zero_tools_never_calls_provider() {
    for bounds in [limits(0, 8), limits(4, 0)] {
        let script = Script::new(vec![]);
        let report = run(&script, bounds).await;
        assert_ne!(report.stop, StopReason::Completed);
        assert_eq!(script.calls(), 0);
    }
}

#[tokio::test]
async fn errors_in_any_content_block_prevent_all_dispatch() {
    let message = call("a").with_content(MessageContentBlock::Error(ErrorContent {
        kind: MessageErrorKind::Other,
        message: "provider failure".into(),
    }));
    let script = Script::new(vec![complete(message, "tool_calls")]);
    let report = run(&script, limits(4, 8)).await;
    assert!(matches!(report.stop, StopReason::Failed(_)));
    assert_eq!(report.successful_tools, 0);
    assert!(responses(&report).is_empty());
}

#[tokio::test]
async fn unexpected_role_result_or_external_dispatch_cannot_execute() {
    let mut external = call("a");
    if let MessageContentBlock::ToolRequest(request) = &mut external.content[0] {
        request.tool_meta = Some(json!({"goose.external_dispatch":true}));
    }
    let user = Message {
        role: Role::User,
        ..call("a")
    };
    let response = call("a").with_tool_response(
        "made-up-result",
        Ok(rmcp::model::CallToolResult::success(vec![])),
    );
    for message in [external, user, response] {
        let script = Script::new(vec![complete(message, "tool_calls")]);
        let report = run(&script, limits(4, 8)).await;
        assert!(matches!(report.stop, StopReason::Failed(_)));
        assert_eq!(report.successful_tools, 0);
        assert!(responses(&report).is_empty());
    }
}

#[tokio::test]
async fn failed_incomplete_token_limited_or_over_limit_streams_never_dispatch_assembled_calls() {
    let mut token_marker = Message::assistant();
    token_marker.metadata.output_token_limit_reached = true;
    let variants = vec![
        Reply::Items(vec![
            Ok((Some(call("a")), Some(usage("tool_calls")))),
            Err(ProviderError::ExecutionError("wire broke".into())),
        ]),
        Reply::Items(vec![Ok((Some(call("a")), None))]),
        Reply::Items(vec![
            Ok((Some(call("a")), Some(usage("tool_calls")))),
            Ok((Some(token_marker), None)),
        ]),
        Reply::Items(vec![
            Ok((Some(call("a")), Some(usage("tool_calls")))),
            Ok((
                Some(
                    Message::assistant()
                        .with_text("x".repeat(crate::response_stream::MAX_TEXT_BYTES + 1)),
                ),
                None,
            )),
        ]),
        complete(call("a"), "length"),
    ];
    for reply in variants {
        let script = Script::new(vec![reply]);
        let report = run(&script, limits(4, 8)).await;
        assert!(matches!(report.stop, StopReason::Failed(_)));
        assert_eq!(report.successful_tools, 0);
        assert!(responses(&report).is_empty());
        assert_eq!(script.calls(), 1);
    }
}

#[tokio::test]
async fn missing_prose_or_tool_finish_without_request_is_not_completion() {
    for reply in [
        complete(Message::assistant().with_thinking("hidden", "sig"), "stop"),
        complete(
            Message::assistant().with_text("tools missing"),
            "tool_calls",
        ),
        Reply::Items(vec![]),
    ] {
        let script = Script::new(vec![reply]);
        let report = run(&script, limits(4, 8)).await;
        assert!(matches!(report.stop, StopReason::Failed(_)));
        assert!(responses(&report).is_empty());
    }
}

#[tokio::test]
async fn cancellation_before_request_makes_no_call() {
    let script = Script::new(vec![]);
    let report = run_loop(
        &script,
        &ModelConfig::new("fixture"),
        async { Ok(()) },
        |_| {},
        limits(4, 8),
    )
    .await;
    assert_eq!(report.stop, StopReason::Cancelled);
    assert_eq!(script.calls(), 0);
}

#[tokio::test]
async fn deadline_and_cancellation_drop_both_pending_setup_and_owned_stream() {
    for setup in [true, false] {
        for cancel in [true, false] {
            let dropped = Arc::new(AtomicBool::new(false));
            let reply = if setup {
                Reply::PendingSetup(dropped.clone())
            } else {
                Reply::PendingTail(
                    vec![Ok((Some(call("a")), Some(usage("tool_calls"))))],
                    dropped.clone(),
                )
            };
            let script = Script::new(vec![reply]);
            let bounds = Limits {
                elapsed: if cancel {
                    MAX_ELAPSED
                } else {
                    Duration::from_millis(5)
                },
                ..limits(4, 8)
            };
            let signal = async {
                if cancel {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                    Ok(())
                } else {
                    std::future::pending().await
                }
            };
            let report = run_loop(
                &script,
                &ModelConfig::new("fixture"),
                signal,
                |_| {},
                bounds,
            )
            .await;
            assert_eq!(
                report.stop,
                if cancel {
                    StopReason::Cancelled
                } else {
                    StopReason::Deadline
                }
            );
            assert!(
                dropped.load(Ordering::SeqCst),
                "owned future/stream must be dropped before return"
            );
            assert_eq!(report.successful_tools, 0);
            assert!(responses(&report).is_empty());
            assert_eq!(report.usage.len(), 1);
            assert!(!report.usage[0].stream_completed);
            if !setup {
                assert_eq!(
                    report.usage[0].latest.as_ref().unwrap().usage.output_tokens,
                    Some(7)
                );
            }
        }
    }
}

#[tokio::test]
async fn startup_failure_and_signal_listener_error_are_noncompletion() {
    let script = Script::new(vec![Reply::Failure]);
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.stop, failed("provider request failed"));
    assert_eq!(report.history.len(), 1);
    let script = Script::new(vec![]);
    let report = run_loop(
        &script,
        &ModelConfig::new("fixture"),
        async { Err(io::Error::other("signal")) },
        |_| {},
        limits(4, 8),
    )
    .await;
    assert_eq!(report.stop, failed("could not listen for Ctrl-C"));
    assert_eq!(script.calls(), 0);
}

#[tokio::test]
async fn model_request_overrides_fail_before_any_call() {
    let script = Script::new(vec![]);
    let mut model = ModelConfig::new("fixture");
    model.request_params = Some([("max_tokens".into(), json!(999999))].into());
    let report = run_loop(
        &script,
        &model,
        std::future::pending(),
        |_| {},
        limits(4, 8),
    )
    .await;
    assert!(matches!(report.stop, StopReason::Failed(_)));
    assert_eq!(script.calls(), 0);
}

#[tokio::test]
async fn actual_wrong_but_valid_arguments_are_not_replaced_by_expected_scenario() {
    let mut args = arguments();
    args.insert("share_count".into(), json!(1));
    let message = Message::assistant().with_tool_request(
        "wrong",
        Ok(CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(args)),
    );
    let script = Script::new(vec![complete(message, "tool_calls"), answer()]);
    let report = run(&script, limits(4, 8)).await;
    assert_eq!(report.scenario_matches, 0);
    assert_eq!(report.successful_tools, 1);
    assert_eq!(
        responses(&report)[0].tool_result.as_ref().unwrap().content[0]
            .as_text()
            .unwrap()
            .text,
        "$0.50"
    );
}

#[tokio::test]
async fn exact_receive_caps_never_allow_an_extra_inference() {
    let text_cap = call("a").with_text("x".repeat(crate::response_stream::MAX_TEXT_BYTES));
    let mut item_cap: Vec<Item> = (0..crate::response_stream::MAX_STREAM_ITEMS - 1)
        .map(|_| Ok((None, None)))
        .collect();
    item_cap.push(Ok((Some(call("a")), Some(usage("tool_calls")))));
    for reply in [complete(text_cap, "tool_calls"), Reply::Items(item_cap)] {
        let script = Script::new(vec![reply]);
        let report = run(&script, limits(4, 8)).await;
        assert!(matches!(report.stop, StopReason::Failed(_)));
        assert_eq!(script.calls(), 1);
        assert_eq!(report.successful_tools, 1); // At the cap, not over it.
    }
}

#[tokio::test]
async fn unparseable_call_gets_a_safe_correlated_error_not_raw_sdk_diagnostics() {
    let message = Message::assistant().with_tool_request(
        "bad",
        Err(ErrorData::invalid_params(
            "private-parser-debug containing raw malformed arguments/reasoning",
            None,
        )),
    );
    let script = Script::new(vec![complete(message, "tool_calls"), answer()]);
    let report = run(&script, limits(4, 8)).await;
    let result = responses(&report)[0];
    assert_eq!(result.id, "bad");
    let error = result.tool_result.as_ref().unwrap_err();
    assert!(error.message.contains("could not be parsed"));
    assert!(!error.message.contains("private-parser-debug"));
    assert_eq!(report.successful_tools, 0);
}
