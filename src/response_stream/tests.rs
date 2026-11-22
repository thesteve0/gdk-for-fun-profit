use super::*;
use futures::stream;
use oi_kit_provider_types::{
    conversation::{
        message::{
            ErrorContent, MessageErrorKind, SystemNotificationType, ToolConfirmationRequest,
        },
        token_usage::{ProviderStats, Usage},
    },
    errors::ProviderError,
};
use rmcp::model::{CallToolRequestParams, CallToolResult, ContentBlock, ErrorData, Role};
use serde_json::json;

type Item = Result<(Option<Message>, Option<ProviderUsage>), ProviderError>;

fn message(blocks: Vec<MessageContentBlock>) -> Message {
    // Fixed timestamp keeps the fixtures deterministic, including byte accounting.
    Message::new(Role::Assistant, 0, blocks)
}

fn text(text: impl Into<String>) -> Message {
    message(vec![MessageContentBlock::text(text)])
}

fn tool() -> MessageContentBlock {
    MessageContentBlock::tool_request(
        "call-1",
        Ok(
            CallToolRequestParams::new("maximum_planned_loss").with_arguments(
                json!({"share_count": 200, "entry_price": "51.20", "stop_price": "50.70"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
        ),
    )
}

fn usage(reason: &str) -> ProviderUsage {
    ProviderUsage::new("fixture-model".into(), Usage::default())
        .with_finish_reasons(vec![reason.into()])
}

fn item(message: Message) -> Item {
    Ok((Some(message), None))
}

fn stream(items: Vec<Item>) -> MessageStream {
    Box::pin(stream::iter(items))
}

async fn receive(items: Vec<Item>) -> Response {
    let mut response = Response::new(1);
    response
        .receive(stream(items), &mut ReceivedBudget::default())
        .await
        .unwrap();
    response
}

#[tokio::test]
async fn missing_ids_share_one_fallback_and_adjacent_text_merges() {
    let response = receive(vec![item(text("maximum ")), item(text("planned loss"))]).await;
    assert_eq!(response.conversation.len(), 1);
    let assembled = response.conversation.first().unwrap();
    assert_eq!(assembled.id.as_deref(), Some("d1-response-1"));
    assert_eq!(
        assembled.content,
        vec![MessageContentBlock::text("maximum planned loss")]
    );
}

#[tokio::test]
async fn fallback_ids_are_call_local() {
    let mut budget = ReceivedBudget::default();
    let mut first = Response::new(1);
    let mut second = Response::new(2);
    first
        .receive(stream(vec![item(text("one"))]), &mut budget)
        .await
        .unwrap();
    second
        .receive(stream(vec![item(text("two"))]), &mut budget)
        .await
        .unwrap();
    assert_ne!(
        first.conversation.first().unwrap().id,
        second.conversation.first().unwrap().id
    );
    let mut combined = first.conversation;
    combined.extend(second.conversation.messages().clone());
    assert_eq!(combined.len(), 2);
}

#[tokio::test]
async fn provider_ids_are_preserved_and_only_equal_adjacent_ids_merge() {
    let response = receive(vec![
        item(text("a").with_id("provider-a")),
        item(text("b").with_id("provider-a")),
        item(text("c").with_id("provider-b")),
        item(text("d")),
        item(text("e").with_id("provider-a")),
    ])
    .await;
    let messages = response.conversation.messages();
    assert_eq!(messages.len(), 4);
    assert_eq!(
        messages.iter().map(|m| m.id.as_deref()).collect::<Vec<_>>(),
        vec![
            Some("provider-a"),
            Some("provider-b"),
            Some("d1-response-1"),
            Some("provider-a")
        ]
    );
    assert_eq!(messages[0].content, vec![MessageContentBlock::text("ab")]);
    assert_eq!(messages[1].content, vec![MessageContentBlock::text("c")]);
    assert_eq!(messages[2].content, vec![MessageContentBlock::text("d")]);
    assert_eq!(messages[3].content, vec![MessageContentBlock::text("e")]);
}

#[tokio::test]
async fn unsigned_thinking_adopts_signature_but_next_unsigned_starts_a_new_block() {
    let chunks = [
        ("first ", ""),
        ("block", ""),
        ("", "sig-a"),
        ("second ", ""),
        ("block", "sig-b"),
        ("!", "sig-b"),
        ("third", "sig-c"),
    ];
    let response = receive(
        chunks
            .into_iter()
            .map(|(thinking, signature)| {
                item(message(vec![MessageContentBlock::thinking(
                    thinking, signature,
                )]))
            })
            .collect(),
    )
    .await;
    assert_eq!(response.conversation.len(), 1);
    assert_eq!(
        response.conversation.first().unwrap().content,
        vec![
            MessageContentBlock::thinking("first block", "sig-a"),
            MessageContentBlock::thinking("second block!", "sig-b"),
            MessageContentBlock::thinking("third", "sig-c"),
        ]
    );
}

#[tokio::test]
async fn multi_block_chunks_are_not_flattened_or_partially_merged() {
    let response = receive(vec![
        item(text("before")),
        item(message(vec![
            MessageContentBlock::text("middle"),
            MessageContentBlock::text("tail"),
        ])),
        item(message(vec![
            MessageContentBlock::thinking("one", ""),
            MessageContentBlock::thinking("two", "signature"),
        ])),
        item(text("after")),
    ])
    .await;
    assert_eq!(
        response.conversation.first().unwrap().content,
        vec![
            MessageContentBlock::text("before"),
            MessageContentBlock::text("middle"),
            MessageContentBlock::text("tail"),
            MessageContentBlock::thinking("one", ""),
            MessageContentBlock::thinking("two", "signature"),
            MessageContentBlock::text("after"),
        ]
    );
}

#[tokio::test]
async fn every_other_sdk_block_survives_assembly_in_order_with_tool_correlation() {
    let blocks = vec![
        MessageContentBlock::image("aW1hZ2U=", "image/png"),
        MessageContentBlock::document("ZG9j", "application/pdf", Some("fixture.pdf".into())),
        tool(),
        MessageContentBlock::tool_request(
            "bad-call",
            Err(ErrorData::invalid_params("bad shape", None)),
        ),
        MessageContentBlock::tool_response(
            "call-1",
            Ok(CallToolResult::success(vec![ContentBlock::text("100.00")])),
        ),
        MessageContentBlock::tool_response(
            "bad-call",
            Err(ErrorData::invalid_params("rejected", None)),
        ),
        MessageContentBlock::ToolConfirmationRequest(ToolConfirmationRequest {
            id: "confirmation".into(),
            tool_name: "fixture".into(),
            arguments: serde_json::Map::new(),
            prompt: Some("confirm?".into()),
        }),
        MessageContentBlock::action_required(
            "action",
            "fixture".into(),
            serde_json::Map::new(),
            None,
        ),
        MessageContentBlock::redacted_thinking("opaque-provider-data"),
        MessageContentBlock::system_notification(
            SystemNotificationType::ProgressMessage,
            "progress",
        ),
        MessageContentBlock::Error(ErrorContent {
            kind: MessageErrorKind::Other,
            message: "content error".into(),
        }),
    ];
    let response = receive(
        blocks
            .iter()
            .cloned()
            .map(|block| item(message(vec![block])))
            .collect(),
    )
    .await;
    assert_eq!(response.conversation.len(), 1);
    assert_eq!(response.conversation.first().unwrap().content, blocks);
    let request = response.conversation.first().unwrap().content[2]
        .as_tool_request()
        .unwrap();
    assert_eq!(request.id, "call-1");
    assert_eq!(
        request
            .tool_call
            .as_ref()
            .unwrap()
            .arguments
            .as_ref()
            .unwrap()["share_count"],
        json!(200)
    );
}

#[tokio::test]
async fn text_does_not_merge_across_a_tool_or_reasoning_block() {
    let response = receive(vec![
        item(text("one")),
        item(message(vec![tool()])),
        item(text("two")),
        item(message(vec![MessageContentBlock::thinking(
            "private", "sig",
        )])),
        item(text("three")),
    ])
    .await;
    assert_eq!(
        response.conversation.first().unwrap().content,
        vec![
            MessageContentBlock::text("one"),
            tool(),
            MessageContentBlock::text("two"),
            MessageContentBlock::thinking("private", "sig"),
            MessageContentBlock::text("three"),
        ]
    );
}

#[tokio::test]
async fn trailing_empty_metadata_sets_output_limit_and_later_false_cannot_clear_it() {
    let mut terminal = message(vec![]);
    terminal.metadata.output_token_limit_reached = true;
    let response = receive(vec![
        item(text("partial")),
        item(terminal),
        item(message(vec![])),
        Ok((None, Some(usage("stop")))),
    ])
    .await;
    assert!(response.token_limit);
    assert!(
        response
            .conversation
            .first()
            .unwrap()
            .metadata
            .output_token_limit_reached
    );
    assert_eq!(
        response.check_finished(),
        Err("model output-token limit reached; response is incomplete")
    );
}

#[tokio::test]
async fn output_limit_on_another_id_is_not_lost_when_sdk_cannot_attach_it() {
    let mut terminal = message(vec![]).with_id("terminal-only");
    terminal.metadata.output_token_limit_reached = true;
    let response = receive(vec![
        item(text("partial").with_id("provider")),
        item(terminal),
        Ok((None, Some(usage("tool_calls")))),
    ])
    .await;
    assert!(response.token_limit);
    assert!(response.check_finished().is_err());
}

#[tokio::test]
async fn latest_usage_snapshot_replaces_every_field_including_unknowns() {
    let mut earlier = usage("tool_calls")
        .with_stats(ProviderStats::default())
        .with_response_id("old-response".into())
        .with_request_id("old-request".into());
    earlier.usage = Usage::new(Some(10), Some(20), Some(30)).with_cache_tokens(Some(3), Some(2));
    earlier.cost = Some(0.25);
    earlier.additional_data = Some(json!({"old": true}).as_object().unwrap().clone());
    let mut latest = usage("stop");
    latest.usage = Usage {
        input_tokens: None,
        output_tokens: Some(7),
        total_tokens: None,
        cache_read_input_tokens: None,
        cache_write_input_tokens: None,
    };
    let expected = serde_json::to_value(&latest).unwrap();
    let response = receive(vec![
        Ok((Some(text("answer")), Some(earlier))),
        Ok((None, Some(latest))),
        Ok((None, None)),
        item(message(vec![])),
    ])
    .await;
    assert_eq!(
        serde_json::to_value(response.usage.as_ref().unwrap()).unwrap(),
        expected
    );
    assert_eq!(response.check_finished(), Ok(()));
}

#[tokio::test]
async fn usage_only_items_are_kept_without_manufacturing_messages() {
    let response = receive(vec![Ok((None, Some(usage("stop"))))]).await;
    assert!(response.conversation.is_empty());
    assert_eq!(response.usage.as_ref().unwrap().usage, Usage::default());
    assert_eq!(response.check_finished(), Ok(()));
}

#[tokio::test]
async fn newer_unknown_finish_status_does_not_inherit_earlier_completion() {
    let latest = ProviderUsage::new("fixture-model".into(), Usage::default());
    let response = receive(vec![
        Ok((None, Some(usage("stop")))),
        Ok((None, Some(latest))),
    ])
    .await;
    assert_eq!(
        response.check_finished(),
        Err("no terminal finish status; response completeness is unknown")
    );
}

#[tokio::test]
async fn empty_stream_empty_items_and_eof_after_text_or_tools_are_not_completion() {
    for items in [
        vec![],
        vec![Ok((None, None))],
        vec![item(message(vec![]))],
        vec![item(text("looks complete"))],
        vec![item(message(vec![tool()]))],
        vec![Ok((
            None,
            Some(ProviderUsage::new("fixture-model".into(), Usage::default())),
        ))],
    ] {
        let response = receive(items).await;
        assert_eq!(
            response.check_finished(),
            Err("no terminal finish status; response completeness is unknown")
        );
    }
}

#[test]
fn only_nonempty_explicit_known_completion_reasons_are_accepted() {
    for reasons in [
        vec!["stop"],
        vec!["end_turn"],
        vec!["tool_calls"],
        vec!["tool_use"],
        vec!["stop", "tool_calls"],
    ] {
        let mut response = Response::new(1);
        response.usage = Some(
            ProviderUsage::new("fixture-model".into(), Usage::default())
                .with_finish_reasons(reasons.into_iter().map(str::to_owned).collect()),
        );
        assert_eq!(response.check_finished(), Ok(()));
    }
    for reasons in [
        vec![],
        vec![""],
        vec!["length"],
        vec!["max_tokens"],
        vec!["content_filter"],
        vec!["cancelled"],
        vec!["unknown"],
        vec!["STOP"],
        vec!["stop", "length"],
    ] {
        let mut response = Response::new(1);
        response.usage = Some(
            ProviderUsage::new("fixture-model".into(), Usage::default())
                .with_finish_reasons(reasons.into_iter().map(str::to_owned).collect()),
        );
        assert!(response.check_finished().is_err());
    }
}

#[tokio::test]
async fn provider_failure_after_complete_tool_and_finish_snapshot_still_fails_receive() {
    let mut response = Response::new(1);
    let mut budget = ReceivedBudget::default();
    let result = response
        .receive(
            stream(vec![
                Ok((Some(message(vec![tool()])), Some(usage("tool_calls")))),
                Err(ProviderError::NetworkError(
                    "synthetic disconnect; not a live request".into(),
                )),
                item(text("must not be consumed")),
            ]),
            &mut budget,
        )
        .await;
    assert_eq!(result, Err("provider stream failed".into()));
    assert_eq!(budget.items, 1);
    assert_eq!(response.conversation.first().unwrap().content, vec![tool()]);
    assert!(response.usage.is_some());
    // A terminal snapshot does not override receive's error: callers must check both.
}

#[test]
fn limited_counter_exact_fit_zero_length_flush_and_oversized_writes() {
    assert_eq!(
        std::mem::size_of::<LimitedCounter>(),
        std::mem::size_of::<usize>()
    );
    let mut counter = LimitedCounter(3);
    assert_eq!(counter.write(b"ab").unwrap(), 2);
    assert_eq!(counter.0, 1);
    assert!(counter.write(b"cd").is_err());
    assert_eq!(
        counter.0, 1,
        "a rejected write must not underflow the remaining budget"
    );
    counter.write_all(b"c").unwrap();
    assert_eq!(counter.0, 0);
    assert_eq!(counter.write(b"").unwrap(), 0);
    counter.flush().unwrap();
    assert!(counter.write_all(b"x").is_err());
}

#[test]
fn serializer_stops_at_counter_limit_without_materializing_large_output() {
    use serde::{ser::SerializeSeq, Serialize, Serializer};
    use std::cell::Cell;

    struct Repeated<'a>(&'a Cell<usize>);
    impl Serialize for Repeated<'_> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            let mut seq = serializer.serialize_seq(Some(10_000))?;
            for _ in 0..10_000 {
                self.0.set(self.0.get() + 1);
                seq.serialize_element(&"x".repeat(32))?;
            }
            seq.end()
        }
    }
    let visits = Cell::new(0);
    let mut counter = LimitedCounter(100);
    assert!(serde_json::to_writer(&mut counter, &Repeated(&visits)).is_err());
    assert!(
        (1..=4).contains(&visits.get()),
        "serialization must stop on the first bounded-writer error"
    );
}

#[test]
fn sdk_counter_matches_small_serialized_fixture_including_escaping_and_usage() {
    let msg = Some(text("é\n\"\\\u{0000}"));
    let snapshot = Some(usage("stop"));
    let expected = serde_json::to_vec(&(&msg, &snapshot)).unwrap().len();
    let mut budget = ReceivedBudget::default();
    budget.account(&msg, &snapshot).unwrap();
    assert_eq!(budget.sdk_bytes, expected);
    assert_eq!(budget.text_bytes, "é\n\"\\\u{0000}".len());
    assert_eq!(budget.items, 1);
}

#[test]
fn sdk_counter_accepts_exact_boundary_and_rejects_one_byte_short_without_overflow() {
    let msg = Some(text("small"));
    let size = serde_json::to_vec(&(&msg, &None::<ProviderUsage>))
        .unwrap()
        .len();
    let mut exact = ReceivedBudget {
        sdk_bytes: MAX_SDK_BYTES - size,
        ..Default::default()
    };
    exact.account(&msg, &None).unwrap();
    assert_eq!(exact.sdk_bytes, MAX_SDK_BYTES);
    assert_eq!(
        exact.account(&None, &None),
        Err("received SDK-data limit reached")
    );
    let mut short = ReceivedBudget {
        sdk_bytes: MAX_SDK_BYTES - size + 1,
        ..Default::default()
    };
    assert_eq!(
        short.account(&msg, &None),
        Err("received SDK-data limit reached")
    );
    assert!(short.sdk_bytes <= MAX_SDK_BYTES);
}

#[test]
fn oversized_nontext_sdk_block_is_rejected_without_counting_it_as_text() {
    let mut budget = ReceivedBudget::default();
    // A single modest fixture crosses the real SDK bound; no giant JSON buffer is built.
    let msg = Some(message(vec![MessageContentBlock::redacted_thinking(
        "x".repeat(MAX_SDK_BYTES),
    )]));
    assert_eq!(
        budget.account(&msg, &None),
        Err("received SDK-data limit reached")
    );
    assert_eq!(budget.text_bytes, 0);
    assert_eq!(budget.sdk_bytes, 0);
}

#[test]
fn text_and_thinking_are_counted_together_in_utf8_bytes_not_characters() {
    let mut budget = ReceivedBudget::default();
    let msg = Some(message(vec![
        MessageContentBlock::text("é".repeat(MAX_TEXT_BYTES / 4)),
        MessageContentBlock::thinking("x".repeat(MAX_TEXT_BYTES / 2), "signature-not-prose"),
    ]));
    budget.account(&msg, &None).unwrap();
    assert_eq!(budget.text_bytes, MAX_TEXT_BYTES);
    assert_eq!(
        budget.account(&Some(text("!")), &None),
        Err("received text/thinking limit reached")
    );
}

#[tokio::test]
async fn text_budget_is_cumulative_across_responses_and_stops_before_append() {
    let mut budget = ReceivedBudget::default();
    let mut first = Response::new(1);
    first
        .receive(
            stream(vec![item(text("x".repeat(MAX_TEXT_BYTES / 2)))]),
            &mut budget,
        )
        .await
        .unwrap();
    let mut second = Response::new(2);
    second
        .receive(
            stream(vec![item(message(vec![MessageContentBlock::thinking(
                "y".repeat(MAX_TEXT_BYTES / 2),
                "sig",
            )]))]),
            &mut budget,
        )
        .await
        .unwrap();
    assert_eq!(budget.text_bytes, MAX_TEXT_BYTES);
    let mut third = Response::new(3);
    assert_eq!(
        third
            .receive(
                stream(vec![item(message(vec![
                    tool(),
                    MessageContentBlock::text("!")
                ]))]),
                &mut budget
            )
            .await,
        Err("received text/thinking limit reached".into())
    );
    assert!(
        third.conversation.is_empty(),
        "even a complete tool in an over-limit item is not appended"
    );
}

#[tokio::test]
async fn sdk_budget_is_cumulative_across_responses_and_counts_usage_only_items() {
    let mut budget = ReceivedBudget::default();
    let mut first = Response::new(1);
    first
        .receive(
            stream(vec![item(message(vec![
                MessageContentBlock::redacted_thinking("x".repeat(MAX_SDK_BYTES / 2)),
            ]))]),
            &mut budget,
        )
        .await
        .unwrap();
    let before = budget.sdk_bytes;
    let mut second = Response::new(2);
    second
        .receive(stream(vec![Ok((None, Some(usage("stop"))))]), &mut budget)
        .await
        .unwrap();
    assert!(budget.sdk_bytes > before);
    let mut third = Response::new(3);
    assert_eq!(
        third
            .receive(
                stream(vec![item(message(vec![
                    MessageContentBlock::redacted_thinking("x".repeat(MAX_SDK_BYTES / 2))
                ]))]),
                &mut budget
            )
            .await,
        Err("received SDK-data limit reached".into())
    );
    assert!(third.conversation.is_empty());
    assert_eq!(budget.text_bytes, 0);
}

#[tokio::test]
async fn item_budget_counts_empty_items_across_calls_and_accepts_exact_limit() {
    let mut budget = ReceivedBudget::default();
    for round in 1..=2 {
        let mut response = Response::new(round);
        let items = (0..MAX_STREAM_ITEMS / 2)
            .map(|_| Ok((None, None)))
            .collect();
        response.receive(stream(items), &mut budget).await.unwrap();
        assert!(response.conversation.is_empty());
    }
    assert_eq!(budget.items, MAX_STREAM_ITEMS);
    let mut third = Response::new(3);
    assert_eq!(
        third
            .receive(
                stream(vec![Ok((
                    Some(message(vec![tool()])),
                    Some(usage("tool_calls"))
                ))]),
                &mut budget
            )
            .await,
        Err("received stream-item limit reached".into())
    );
    assert!(third.conversation.is_empty());
    assert!(third.usage.is_none());
}

#[test]
fn exact_receive_caps_are_exhausted_for_subsequent_inference() {
    for budget in [
        ReceivedBudget {
            text_bytes: MAX_TEXT_BYTES,
            ..Default::default()
        },
        ReceivedBudget {
            sdk_bytes: MAX_SDK_BYTES,
            ..Default::default()
        },
        ReceivedBudget {
            items: MAX_STREAM_ITEMS,
            ..Default::default()
        },
    ] {
        assert!(budget.exhausted().is_some());
    }
    assert!(ReceivedBudget::default().exhausted().is_none());
}

#[tokio::test]
async fn wrong_role_cannot_hide_by_merging_into_an_assistant_message_with_the_same_id() {
    let first = Message::assistant().with_id("same").with_text("prefix");
    let wrong = Message::user().with_id("same").with_text("must not merge");
    let mut response = Response::new(1);
    let result = response
        .receive(
            stream(vec![item(first), item(wrong)]),
            &mut ReceivedBudget::default(),
        )
        .await;
    assert_eq!(
        result,
        Err("provider returned a non-assistant message".into())
    );
    assert_eq!(
        response.conversation.messages()[0].as_concat_text(),
        "prefix"
    );
}
