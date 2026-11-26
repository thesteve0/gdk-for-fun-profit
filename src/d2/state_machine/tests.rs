use super::*;
use oi_kit_agent::operation::{Operation, OperationResult};
use oi_kit_provider_types::conversation::{message::MessageErrorKind, token_usage::Usage};
use serde_json::json;

fn runtime() -> Result<Runtime> {
    let runtime = Runtime::default();
    runtime.append_user("Hypothetical calculation")?;
    Ok(runtime)
}

fn emitter() -> Emitter {
    let (tx, rx) = mpsc::unbounded_channel();
    drop(rx);
    Emitter::new(tx, CancellationToken::new())
}

fn completion(reason: &str) -> Effect {
    Effect::Usage(
        ProviderUsage::new("offline-fixture".to_owned(), Usage::default())
            .with_finish_reasons(vec![reason.to_owned()]),
    )
}

fn call(shares: u32) -> CallToolRequestParams {
    CallToolRequestParams::new(calculator::TOOL_NAME).with_arguments(
        json!({"entry_price":"51.20", "stop_price":"50.70", "share_count":shares})
            .as_object()
            .expect("fixture is an object")
            .clone(),
    )
}

#[tokio::test]
async fn effects_feed_next_snapshot_and_sdk_correlates_every_distinct_request() -> Result<()> {
    let runtime = runtime()?;
    let emit = emitter();
    let initial = runtime.load(SESSION_ID).await?;
    let request = Message::assistant()
        .with_id("assistant-request")
        .with_thinking("Private reasoning", "signature")
        .with_tool_request("request-200", Ok(call(200)))
        .with_tool_request("request-100", Ok(call(100)));
    let mut effects = vec![completion("tool_calls"), request.clone().into()];
    for effect in &mut effects {
        effect.ensure_message_ids();
    }
    runtime.apply_effects(&initial, &mut effects, &emit).await?;

    let next = runtime.load(SESSION_ID).await?;
    assert_eq!(initial.conversation.messages().len(), 1);
    assert_eq!(next.conversation.messages()[1], request);
    let tools = ToolOperation::new().with_provider(Arc::new(Calculator));
    let OperationResult::Applied(mut result) = tools.run(&next, &next.conversation, &emit).await?
    else {
        bail!("SDK did not execute the pending requests");
    };
    runtime
        .apply_effects(&next, &mut result.effects, &emit)
        .await?;

    let updated = runtime.load(SESSION_ID).await?;
    let responses = &updated.conversation.messages()[2].content;
    assert_eq!(responses.len(), 2);
    for (block, (id, expected)) in responses
        .iter()
        .zip([("request-200", "$100.00"), ("request-100", "$50.00")])
    {
        let MessageContentBlock::ToolResponse(response) = block else {
            bail!("SDK returned a non-result block");
        };
        assert_eq!(response.id, id);
        let output = response
            .tool_result
            .as_ref()
            .expect("valid calculator call");
        assert_eq!(
            output.content[0].as_text().expect("text result").text,
            expected
        );
    }
    assert!(matches!(
        tools.run(&updated, &updated.conversation, &emit).await?,
        OperationResult::<Effect>::NotApplicable
    ));
    Ok(())
}

#[tokio::test]
async fn incomplete_or_failed_batches_never_enter_executable_state() -> Result<()> {
    let request = Message::assistant().with_tool_request("uncommitted", Ok(call(200)));
    let mut truncated = request.clone();
    truncated.metadata.output_token_limit_reached = true;
    let failure = Message::assistant().with_error(MessageErrorKind::Other, "stream failed");
    let unknown_completion = Effect::Usage(ProviderUsage::new(
        "offline-fixture".to_owned(),
        Usage::default(),
    ));
    for mut effects in [
        vec![request.clone().into()],
        vec![unknown_completion, request.clone().into()],
        vec![completion("length"), request.clone().into()],
        vec![completion("content_filter"), request.clone().into()],
        vec![completion("tool_calls"), truncated.into()],
        vec![completion("tool_calls"), request.into(), failure.into()],
    ] {
        let runtime = runtime()?;
        let emit = emitter();
        let initial = runtime.load(SESSION_ID).await?;
        assert!(runtime
            .apply_effects(&initial, &mut effects, &emit)
            .await
            .is_err());
        let unchanged = runtime.load(SESSION_ID).await?;
        assert_eq!(
            unchanged.conversation.messages(),
            initial.conversation.messages()
        );
        let tools = ToolOperation::new().with_provider(Arc::new(Calculator));
        assert!(matches!(
            tools
                .run(&unchanged, &unchanged.conversation, &emit)
                .await?,
            OperationResult::<Effect>::NotApplicable
        ));
    }
    Ok(())
}

#[test]
fn answer_contains_only_final_visible_text_not_reasoning_or_prior_turns() -> Result<()> {
    let conversation = Conversation::new_unvalidated([
        Message::user().with_text("Earlier question"),
        Message::assistant().with_text("Earlier answer"),
        Message::user().with_text("Current question"),
        Message::assistant()
            .with_id("final-a")
            .with_thinking("Do not display this", "signature")
            .with_text("Educational explanation."),
        Message::assistant()
            .with_id("final-b")
            .with_text("Execution uncertainty matters."),
    ]);
    assert_eq!(
        answer_text(&conversation)?,
        "Educational explanation.\nExecution uncertainty matters."
    );
    assert!(answer_text(&Conversation::new_unvalidated([
        Message::user().with_text("Question"),
        Message::assistant().with_thinking("Not an answer", "signature"),
    ]))
    .is_err());
    Ok(())
}

#[tokio::test]
async fn learner_turns_keep_history_but_a_new_selection_is_empty() -> Result<()> {
    let runtime = runtime()?;
    let emit = emitter();
    let initial = runtime.load(SESSION_ID).await?;
    let welcome = Message::assistant()
        .with_id("welcome")
        .with_thinking("Private reasoning", "signature")
        .with_text("What would you like to understand?");
    runtime
        .apply_effects(
            &initial,
            &mut [completion("stop"), welcome.clone().into()],
            &emit,
        )
        .await?;

    runtime.append_user("What is a stop order?")?;
    let next = runtime.load(SESSION_ID).await?;
    assert_eq!(next.conversation.len(), 3);
    assert_eq!(next.conversation.messages()[1], welcome);
    assert!(answer_text(&next.conversation).is_err());
    runtime
        .apply_effects(
            &next,
            &mut [
                completion("stop"),
                Message::assistant()
                    .with_text("A trigger is not a fill.")
                    .into(),
            ],
            &emit,
        )
        .await?;
    let updated = runtime.load(SESSION_ID).await?;
    assert_eq!(
        answer_text(&updated.conversation)?,
        "A trigger is not a fill."
    );
    assert_eq!(initial.conversation.len(), 1);
    let fresh = Runtime::default().load(SESSION_ID).await?;
    assert!(fresh.conversation.is_empty());
    Ok(())
}

#[tokio::test]
async fn request_preparer_keeps_context_separate_and_forwards_the_calculator() -> Result<()> {
    let runtime = Runtime::default();
    assert!(runtime.load(SESSION_ID).await?.conversation.is_empty());
    let prompt = Prompt("Domain-specific teaching instructions".to_owned());
    for (index, input) in ["First learner question", "Follow-up question"]
        .into_iter()
        .enumerate()
    {
        runtime.append_user(input)?;
        let snapshot = runtime.load(SESSION_ID).await?;
        assert_eq!(snapshot.conversation.len(), index + 1);
        assert_eq!(snapshot.conversation.messages()[0].role, Role::User);
        assert_eq!(
            snapshot.conversation.messages()[0].as_concat_text(),
            "First learner question"
        );
        let prepared = prompt
            .prepare(
                &snapshot,
                &snapshot.conversation,
                InferenceInput {
                    tools: vec![calculator::tool_definition()],
                    ..Default::default()
                },
            )
            .await?;
        assert_eq!(
            prepared.system_prompt,
            "Domain-specific teaching instructions"
        );
        assert!(prepared.additional_messages.is_empty());
        assert_eq!(prepared.tools.len(), 1);
        assert_eq!(prepared.tools[0].name.as_ref(), calculator::TOOL_NAME);
        assert!(snapshot.conversation.messages().iter().all(|message| {
            !message
                .as_concat_text()
                .contains("Domain-specific teaching instructions")
        }));
        assert_eq!(
            runtime.load(SESSION_ID).await?.conversation,
            snapshot.conversation
        );
    }
    Ok(())
}
