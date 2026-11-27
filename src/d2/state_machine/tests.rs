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
    let tools = ToolOperation::new().with_provider(Arc::new(Capabilities));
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
        let tools = ToolOperation::new().with_provider(Arc::new(Capabilities));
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

fn proposal_call(quote: &str) -> CallToolRequestParams {
    CallToolRequestParams::new(proposal::TOOL_NAME).with_arguments(
        json!({
            "category": "stated_goals",
            "note": "The learner wants to understand planned loss.",
            "learner_quote": quote
        })
        .as_object()
        .expect("fixture object")
        .clone(),
    )
}

#[tokio::test]
async fn sdk_proposals_use_real_first_input_and_original_ids_for_this_turn_only() -> Result<()> {
    use crate::d4::tests::StubProvider;

    let provider = Arc::new(StubProvider::new(vec![
        (
            Message::assistant().with_text("ASSISTANT_ONLY_GOAL"),
            Some("stop"),
        ),
        (
            Message::assistant()
                .with_tool_request(
                    "real-first-input",
                    Ok(proposal_call("understand planned loss")),
                )
                .with_tool_request(
                    "assistant-fabrication",
                    Ok(proposal_call("ASSISTANT_ONLY_GOAL")),
                ),
            Some("tool_calls"),
        ),
        (
            Message::assistant().with_text("Notes are proposals, not saved records."),
            Some("stop"),
        ),
        (
            Message::assistant().with_text("Let us continue."),
            Some("stop"),
        ),
    ]));
    let runtime = Runtime::default();
    let model = ModelConfig::new("offline-fixture");
    run_turn(
        provider.clone(),
        model.clone(),
        &runtime,
        "Tutor behavior",
        "I want to understand planned loss.",
    )
    .await?;
    assert!(runtime.proposals()?.is_empty());
    let answer = run_turn(
        provider.clone(),
        model.clone(),
        &runtime,
        "Tutor behavior",
        "What should we discuss next?",
    )
    .await?;
    assert_eq!(answer, "Notes are proposals, not saved records.");
    let proposals = runtime.proposals()?;
    assert_eq!(proposals.len(), 1);
    assert_eq!(proposals[0].learner_quote, "understand planned loss");

    // The next inference sees SDK-dispatched results with both original IDs.
    let after_tools = provider.requests.lock().unwrap()[2].clone();
    let results = after_tools
        .messages
        .iter()
        .flat_map(|message| &message.content)
        .filter_map(|block| match block {
            MessageContentBlock::ToolResponse(response) => Some(response),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].id, "real-first-input");
    let accepted = results[0]
        .tool_result
        .as_ref()
        .expect("valid real provenance");
    assert_eq!(
        accepted.structured_content.as_ref().unwrap()["status"],
        "proposal_not_saved"
    );
    assert_eq!(results[1].id, "assistant-fabrication");
    assert!(results[1].tool_result.is_err());
    assert_eq!(after_tools.system, "Tutor behavior");
    assert_eq!(after_tools.tools.len(), 2);
    assert!(after_tools
        .tools
        .iter()
        .any(|tool| tool.name == calculator::TOOL_NAME));
    assert!(after_tools
        .tools
        .iter()
        .any(|tool| tool.name == proposal::TOOL_NAME));

    run_turn(
        provider.clone(),
        model,
        &runtime,
        "Tutor behavior",
        "Continue the lesson.",
    )
    .await?;
    assert!(
        runtime.proposals()?.is_empty(),
        "do not reoffer last turn's proposals"
    );
    assert_eq!(
        runtime.learner_messages()?.len(),
        3,
        "tool results are not learner speech"
    );
    assert_eq!(provider.requests.lock().unwrap().len(), 4);
    Ok(())
}

#[tokio::test]
async fn rejected_inference_batches_never_execute_proposals() -> Result<()> {
    use crate::d4::tests::StubProvider;

    let request = Message::assistant().with_tool_request(
        "must-not-execute",
        Ok(proposal_call("Hypothetical calculation")),
    );
    let mut truncated = request.clone();
    truncated.metadata.output_token_limit_reached = true;
    let failed = request
        .clone()
        .with_error(MessageErrorKind::Other, "failed batch");
    for (response, finish) in [
        (request.clone(), None),
        (request, Some("length")),
        (truncated, Some("tool_calls")),
        (failed, Some("tool_calls")),
    ] {
        let provider = Arc::new(StubProvider::new(vec![(response, finish)]));
        let runtime = Runtime::default();
        assert!(run_turn(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &runtime,
            "Tutor behavior",
            "Hypothetical calculation"
        )
        .await
        .is_err());
        let conversation = runtime.conversation()?;
        assert_eq!(
            conversation.len(),
            1,
            "reject all assistant effects, not just the error"
        );
        assert_eq!(conversation.messages()[0].role, Role::User);
        assert!(runtime.proposals()?.is_empty());
        assert_eq!(provider.requests.lock().unwrap().len(), 1);
        let snapshot = runtime.load(SESSION_ID).await?;
        let tools = ToolOperation::new().with_provider(Arc::new(Capabilities));
        assert!(matches!(
            tools
                .run(&snapshot, &snapshot.conversation, &emitter())
                .await?,
            OperationResult::<Effect>::NotApplicable
        ));
    }
    Ok(())
}

#[tokio::test]
async fn generated_completions_have_no_tools_or_live_runtime_side_effects() -> Result<()> {
    use crate::d4::tests::StubProvider;

    let runtime = runtime()?;
    let before = runtime.conversation()?;
    let genuine = runtime.learner_messages()?;
    for finish in [Some("stop"), None] {
        let provider = Arc::new(StubProvider::new(vec![(
            Message::assistant().with_text("Generated summary"),
            finish,
        )]));
        let result = complete_text(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            "Summarize only",
            "Generated application input",
        )
        .await;
        if finish.is_some() {
            assert_eq!(result?, "Generated summary");
        } else {
            assert!(
                result.is_err(),
                "summary completion also needs finish evidence"
            );
        }
        let requests = provider.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].system, "Summarize only");
        assert!(requests[0].tools.is_empty());
        assert_eq!(requests[0].messages.len(), 1);
        assert_eq!(
            requests[0].messages[0].as_concat_text(),
            "Generated application input"
        );
        assert_eq!(runtime.conversation()?, before);
        assert_eq!(runtime.learner_messages()?, genuine);
    }
    Ok(())
}

#[tokio::test]
async fn clearing_model_history_retains_original_learner_provenance() -> Result<()> {
    use crate::d4::tests::StubProvider;

    let runtime = runtime()?;
    let genuine = runtime.learner_messages()?;
    runtime.clear_history()?;
    assert!(runtime.conversation()?.is_empty());
    assert_eq!(runtime.learner_messages()?, genuine);
    let provider = Arc::new(StubProvider::new(vec![
        (
            Message::assistant().with_tool_request(
                "before-compaction",
                Ok(proposal_call("Hypothetical calculation")),
            ),
            Some("tool_calls"),
        ),
        (
            Message::assistant().with_text("A supported proposal."),
            Some("stop"),
        ),
    ]));
    run_turn(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &runtime,
        "Current summary context",
        "Now discuss execution uncertainty.",
    )
    .await?;
    assert_eq!(runtime.proposals()?.len(), 1);
    assert_eq!(
        runtime.proposals()?[0].learner_quote,
        "Hypothetical calculation"
    );
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests[0].messages.len(), 1);
    assert_eq!(
        requests[0].messages[0].as_concat_text(),
        "Now discuss execution uncertainty."
    );
    Ok(())
}
