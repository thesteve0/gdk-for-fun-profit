use super::*;

#[test]
fn only_exact_commands_are_application_controls() {
    assert_eq!(reply_action(" /finish "), Reply::Finish);
    assert_eq!(reply_action("/quit"), Reply::Quit);
    assert_eq!(reply_action(" \t"), Reply::Empty);
    for text in ["Explain /finish to me", "  What is a stop?  "] {
        assert_eq!(reply_action(text), Reply::Message(text));
    }
}

#[test]
fn unknown_command_like_input_is_rejected_locally() {
    for text in [
        "/help",
        "/finish later",
        "/quit now",
        "/learnedness",
        "\\finish",
        " \\finish ",
        " /unknown ",
        "/",
        "\\",
    ] {
        assert_eq!(reply_action(text), Reply::UnknownCommand);
    }
}

#[test]
fn context_contains_contract_and_guidance_but_no_reference_material_or_welcome() -> Result<()> {
    let context = load_context()?;
    assert_eq!(
        context,
        [
            include_str!("../tutor-contract.md"),
            include_str!("../getting-started-guidance.md"),
        ]
        .join("\n\n")
    );
    assert!(!context.contains(WELCOME));
    assert!(!context.contains("# Getting started in day trading — educational material"));
    assert!(!context.contains("## Source attribution"));
    for boundary in [
        "educational day-trading learning partner",
        "Give no personalized recommendations",
        "Prices must be decimal strings",
        "never invent them or fabricate tool results",
        "Do not force a calculation for conceptual questions.",
        "fees, slippage, gaps, and execution uncertainty",
        "nor a guaranteed realized-loss ceiling",
        "Respond directly to the learner's message",
        "optional starting points, not required steps",
        "you MUST incorporate it into your answer and cite it appropriately",
    ] {
        assert!(context.contains(boundary), "missing boundary: {boundary}");
    }
    for supplied_answer_or_inputs in ["$100.00", "$50.00", "$51.20", "200 shares"] {
        assert!(!context.contains(supplied_answer_or_inputs));
    }
    Ok(())
}

#[test]
fn prose_hides_common_markup_without_changing_values_or_arithmetic() {
    let original = "### Example\nThe **planned loss** is `$100.00`.\n*Orders* are not fills.\n2 * 3 * 4 = 24; 2*3*4 = 24; a*b*c.\n| entry | stop |\n#hashtag\n* a list item";
    let expected = "Example\nThe planned loss is $100.00.\nOrders are not fills.\n2 * 3 * 4 = 24; 2*3*4 = 24; a*b*c.\n| entry | stop |\n#hashtag\n* a list item";
    assert_eq!(render_prose(original), expected);
    assert!(original.contains("**planned loss**"));
    assert_eq!(
        render_prose("Unpaired `code and *asterisk"),
        "Unpaired `code and *asterisk"
    );
    assert_eq!(render_prose(""), "");
}

use crate::d4::tests::{Fixture, StubProvider};
use oi_kit_provider_types::conversation::message::Message;
use rmcp::model::CallToolRequestParams;
use serde_json::json;
use std::io::Cursor;

fn answer(text: &str) -> (Message, Option<&'static str>) {
    (Message::assistant().with_text(text), Some("stop"))
}

fn compacted(text: &str, quote: &str) -> (Message, Option<&'static str>) {
    answer(&json!({"summary":text, "learner_quotes":[quote]}).to_string())
}

fn proposed(quote: &str) -> (Message, Option<&'static str>) {
    let call = CallToolRequestParams::new(proposal::TOOL_NAME).with_arguments(
        json!({"category":"stated_goals", "note":"QUEUED_GOAL", "learner_quote":quote})
            .as_object()
            .unwrap()
            .clone(),
    );
    (
        Message::assistant().with_tool_request("proposal-id", Ok(call)),
        Some("tool_calls"),
    )
}

#[tokio::test]
async fn chooser_welcome_blank_controls_and_early_learned_never_infer_or_write() -> Result<()> {
    let fixture = Fixture::new(Some("EXISTING_FIXTURE_LEARNING"));
    let provider = Arc::new(StubProvider::new(vec![]));
    let mut input = Cursor::new(
        "\n1\n\n/help\n\\finish\n/finish later\n/learned\n/learned done\n/finish\n2\n/quit\n",
    );
    run_with_input(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &mut input,
        &fixture.path,
    )
    .await?;
    assert!(provider.requests.lock().unwrap().is_empty());
    assert_eq!(
        fs::read_to_string(&fixture.path)?,
        "EXISTING_FIXTURE_LEARNING"
    );
    Ok(())
}

#[tokio::test]
async fn fresh_selections_reset_history_and_read_consent() -> Result<()> {
    let fixture = Fixture::new(Some("EXISTING_FIXTURE_LEARNING"));
    let provider = Arc::new(StubProvider::new(vec![
        answer("First answer."),
        answer("Second answer."),
    ]));
    let mut input = Cursor::new("2\nFirst question\n/finish\n1\nSecond question\n/quit\n");
    run_with_input(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &mut input,
        &fixture.path,
    )
    .await?;
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 2);
    assert!(requests[0].system.contains("EXISTING_FIXTURE_LEARNING"));
    assert!(!requests[1].system.contains("EXISTING_FIXTURE_LEARNING"));
    for (request, expected) in requests.iter().zip(["First question", "Second question"]) {
        assert_eq!(request.messages.len(), 1);
        assert_eq!(request.messages[0].as_concat_text(), expected);
        assert!(!request.system.contains(WELCOME));
    }
    assert_eq!(
        fs::read_to_string(&fixture.path)?,
        "EXISTING_FIXTURE_LEARNING"
    );
    Ok(())
}

#[tokio::test]
async fn continue_saves_without_read_consent_then_uses_only_summary_and_new_input() -> Result<()> {
    let fixture = Fixture::new(Some("UNREAD_PRIVATE_FIXTURE_LEARNING"));
    let provider = Arc::new(StubProvider::new(vec![
        answer("RAW_TUTOR_ANSWER"),
        compacted("Compact risk discussion.", "RAW_FIRST_QUESTION"),
        answer("Fees affect realized loss."),
    ]));
    let mut input = Cursor::new("1\nRAW_FIRST_QUESTION\n/learned Risk\nWhat about fees?\n/quit\n");
    run_with_input(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &mut input,
        &fixture.path,
    )
    .await?;
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    for request in requests.iter() {
        assert!(!request.system.contains("UNREAD_PRIVATE_FIXTURE_LEARNING"));
        assert!(!request.system.contains(CONTINUE));
        assert!(!request.system.contains(DONE));
        assert!(!request.system.contains("Approx. context:"));
        for message in &request.messages {
            assert!(!message
                .as_concat_text()
                .contains("UNREAD_PRIVATE_FIXTURE_LEARNING"));
            assert!(!message.as_concat_text().contains(CONTINUE));
            assert!(!message.as_concat_text().contains("Approx. context:"));
        }
    }
    assert!(requests[1].tools.is_empty());
    assert!(requests[2].system.contains("Compact risk discussion."));
    assert!(!requests[2].system.contains("RAW_FIRST_QUESTION"));
    assert!(!requests[2].system.contains("RAW_TUTOR_ANSWER"));
    assert!(requests[2]
        .system
        .contains("Prices must be decimal strings"));
    assert_eq!(requests[2].messages.len(), 1);
    assert_eq!(requests[2].messages[0].as_concat_text(), "What about fees?");
    let saved = fs::read_to_string(&fixture.path)?;
    assert!(saved.starts_with("UNREAD_PRIVATE_FIXTURE_LEARNING"));
    assert!(saved.contains("## Risk"));
    assert!(saved.contains("Compact risk discussion."));
    assert!(!saved.contains(CONTINUE));
    assert!(!saved.contains(DONE));
    assert!(!saved.contains("Approx. context:"));
    assert_eq!(CONTINUE, "How should we explore this topic further?");
    Ok(())
}

#[tokio::test]
async fn done_clears_context_and_provenance_stays_in_loop_and_requires_reselection_to_reload(
) -> Result<()> {
    let fixture = Fixture::new(Some("PRIOR_FIXTURE_LEARNING"));
    let provider = Arc::new(StubProvider::new(vec![
        answer("First explanation."),
        compacted("Saved risk discussion.", "FIRST_DISCUSSION"),
        proposed("FIRST_DISCUSSION"), // No longer genuine input in the new discussion.
        answer("New explanation."),
        answer("Reloaded explanation."),
    ]));
    let mut input = Cursor::new("2\nFIRST_DISCUSSION\n/learned done Risk\n\\finish\n/help\nSECOND_DISCUSSION\n/finish\n2\nRELOAD_QUESTION\n/quit\n");
    run_with_input(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &mut input,
        &fixture.path,
    )
    .await?;
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 5);
    assert!(requests[0].system.contains("PRIOR_FIXTURE_LEARNING"));
    assert!(!requests[2].system.contains("PRIOR_FIXTURE_LEARNING"));
    assert!(!requests[2].system.contains("Saved risk discussion."));
    assert_eq!(requests[2].messages.len(), 1);
    assert_eq!(
        requests[2].messages[0].as_concat_text(),
        "SECOND_DISCUSSION"
    );
    let result = requests[3]
        .messages
        .iter()
        .flat_map(|message| &message.content)
        .find_map(|block| block.as_tool_response())
        .unwrap();
    assert!(
        result.tool_result.is_err(),
        "done must clear original learner provenance"
    );
    assert!(requests[4].system.contains("Saved risk discussion."));
    assert!(requests[4].system.contains("PRIOR_FIXTURE_LEARNING"));
    assert_eq!(requests[4].messages.len(), 1);
    assert_eq!(requests[4].messages[0].as_concat_text(), "RELOAD_QUESTION");
    assert_eq!(DONE, "Lesson saved to learnings and history cleared to start a new discussion. To load the previous learning into the discussion please start a new session and select a session with previous learnings ");
    Ok(())
}

#[tokio::test]
async fn independent_proposal_approval_only_queues_and_never_saves_or_infers() -> Result<()> {
    for approval in ["yes", "", "no", "/quit"] {
        let fixture = Fixture::new(Some("Original fixture notes"));
        let provider = Arc::new(StubProvider::new(vec![
            proposed("MY_GOAL"),
            answer("Normal completed answer."),
        ]));
        let mut input = Cursor::new(format!("1\nMY_GOAL\n{approval}\n/quit\n"));
        run_with_input(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
        )
        .await?;
        assert_eq!(provider.requests.lock().unwrap().len(), 2);
        assert_eq!(fs::read_to_string(&fixture.path)?, "Original fixture notes");
    }
    Ok(())
}

#[tokio::test]
async fn learned_saves_only_locally_approved_proposals_not_approval_text() -> Result<()> {
    for (approval, count) in [("y", 1), ("", 0), ("n", 0)] {
        let fixture = Fixture::new(None);
        let provider = Arc::new(StubProvider::new(vec![
            proposed("MY_GOAL"),
            answer("Normal completed answer."),
            compacted("A compact explanation.", "MY_GOAL"),
        ]));
        let mut input = Cursor::new(format!(
            "1\nMY_GOAL\n{approval}\n/learned done Goals\n/quit\n"
        ));
        run_with_input(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &mut input,
            &fixture.path,
        )
        .await?;
        let requests = provider.requests.lock().unwrap();
        assert_eq!(requests.len(), 3);
        let payload: serde_json::Value =
            serde_json::from_str(&requests[2].messages[0].as_concat_text())?;
        assert_eq!(payload["approved_notes"].as_array().unwrap().len(), count);
        assert_eq!(payload["discussion"].as_array().unwrap().len(), 2);
        assert_eq!(payload["discussion"][0]["text"], "MY_GOAL");
        let saved = fs::read_to_string(&fixture.path)?;
        assert_eq!(saved.contains("QUEUED_GOAL"), count == 1);
        assert!(!saved.contains("/learned done"));
    }
    Ok(())
}

#[tokio::test]
async fn duplicate_save_does_not_clear_or_compact_the_current_discussion() -> Result<()> {
    let summary = compaction::Summary {
        summary: "Already saved discussion.".into(),
        learner_quotes: vec!["MY_QUESTION".into()],
    };
    let fixture = Fixture::new(None);
    memory::append(&fixture.path, &summary.record_entry("Risk", &[])?)?;
    let before = fs::read_to_string(&fixture.path)?;
    let provider = Arc::new(StubProvider::new(vec![
        answer("Original explanation."),
        compacted("Already saved discussion.", "MY_QUESTION"),
        answer("The discussion still has its history."),
    ]));
    let mut input = Cursor::new("1\nMY_QUESTION\n/learned done Risk\nFOLLOW_UP\n/quit\n");
    run_with_input(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &mut input,
        &fixture.path,
    )
    .await?;
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[2].messages.len(), 3);
    assert_eq!(requests[2].messages[0].as_concat_text(), "MY_QUESTION");
    assert_eq!(
        requests[2].messages[1].as_concat_text(),
        "Original explanation."
    );
    assert!(!requests[2].system.contains("Already saved discussion."));
    assert_eq!(fs::read_to_string(&fixture.path)?, before);
    Ok(())
}

#[tokio::test]
async fn finish_discards_queued_approval_and_previous_selection_provenance() -> Result<()> {
    let fixture = Fixture::new(None);
    let provider = Arc::new(StubProvider::new(vec![
        proposed("FIRST_GOAL"),
        answer("First explanation."),
        proposed("FIRST_GOAL"),
        answer("Second explanation."),
        compacted("New selection discussion.", "SECOND_GOAL"),
    ]));
    let mut input =
        Cursor::new("1\nFIRST_GOAL\nyes\n/finish\n1\nSECOND_GOAL\n/learned done\n/quit\n");
    run_with_input(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &mut input,
        &fixture.path,
    )
    .await?;
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 5);
    let input: serde_json::Value = serde_json::from_str(&requests[4].messages[0].as_concat_text())?;
    assert_eq!(input["approved_notes"], json!([]));
    assert!(!fs::read_to_string(&fixture.path)?.contains("QUEUED_GOAL"));
    Ok(())
}

#[test]
fn context_estimate_counts_instructions_memory_history_and_tools_not_hidden_messages() {
    let empty = Conversation::default();
    let baseline = approximate_context_tokens("", &empty);
    assert!(baseline > 0, "advertised tool schemas are part of context");
    let text = "a".repeat(4_000);
    assert_eq!(approximate_context_tokens(&text, &empty), baseline + 1_000);
    assert_eq!(
        approximate_context_tokens(&"风".repeat(4_000), &empty),
        baseline + 1_000
    );

    let system = format!(
        "Tutor instructions\n\n{}",
        memory::data_context("Saved learnings", &text)
    );
    assert!(approximate_context_tokens(&system, &empty) > baseline);
    let conversation = Conversation::new_unvalidated([
        Message::user().with_text("Learner question"),
        Message::assistant().with_text("Tutor explanation"),
        Message::user().with_tool_response(
            "calculation-id",
            Ok(rmcp::model::CallToolResult::success(vec![
                rmcp::model::ContentBlock::text(&text),
            ])),
        ),
    ]);
    let before = conversation.clone();
    let with_history = approximate_context_tokens(&system, &conversation);
    assert!(with_history > approximate_context_tokens(&system, &empty));
    assert_eq!(conversation, before, "measurement does not change history");
    let mut hidden = Message::assistant().with_text(text);
    hidden.metadata.agent_visible = false;
    let mut with_hidden = conversation;
    with_hidden.push(hidden);
    assert_eq!(
        approximate_context_tokens(&system, &with_hidden),
        with_history
    );
}

#[tokio::test]
async fn context_estimate_shrinks_after_compaction_and_resets_after_done() -> Result<()> {
    let instructions = "Tutor instructions";
    let runtime = Runtime::default();
    let provider = Arc::new(StubProvider::new(vec![answer(
        &"Tutor explanation. ".repeat(1_000),
    )]));
    run_turn(
        provider,
        ModelConfig::new("offline-fixture"),
        &runtime,
        instructions,
        &"Learner question. ".repeat(1_000),
    )
    .await?;
    let before = approximate_context_tokens(instructions, &runtime.conversation()?);
    let genuine = runtime.learner_messages()?;
    runtime.clear_history()?;
    let compacted = format!(
        "{instructions}\n\n{}",
        memory::data_context("Current discussion summary", "A short summary.")
    );
    let after = approximate_context_tokens(&compacted, &runtime.conversation()?);
    assert!(after < before);
    assert_eq!(runtime.learner_messages()?, genuine);
    assert_eq!(
        after,
        approximate_context_tokens(&compacted, &Conversation::default()),
        "original learner provenance is outside model context"
    );

    let fresh = Runtime::default();
    assert_eq!(
        approximate_context_tokens(instructions, &fresh.conversation()?),
        approximate_context_tokens(instructions, &Conversation::default())
    );
    assert!(approximate_context_tokens(instructions, &fresh.conversation()?) < after);
    Ok(())
}

#[test]
fn context_footer_is_purple_only_when_color_is_enabled() {
    assert_eq!(
        render_context_size(1250, true),
        "\x1b[35mApprox. context: ~1250 tokens\x1b[0m"
    );
    assert_eq!(
        render_context_size(1250, false),
        "Approx. context: ~1250 tokens"
    );
}

#[tokio::test]
async fn local_reply_and_context_footer_never_enter_history_or_provenance() -> Result<()> {
    let runtime = Runtime::default();
    let provider = Arc::new(StubProvider::new(vec![answer("Tutor explanation.")]));
    run_turn(
        provider,
        ModelConfig::new("offline-fixture"),
        &runtime,
        "Tutor instructions",
        "Learner question",
    )
    .await?;
    let before = runtime.conversation()?;
    let genuine = runtime.learner_messages()?;
    print_tutor(WELCOME, "Tutor instructions", "", &runtime)?;
    print_tutor(CONTINUE, "Tutor instructions", "", &runtime)?;
    print_tutor(DONE, "Tutor instructions", "", &runtime)?;
    assert_eq!(runtime.conversation()?, before);
    assert_eq!(runtime.learner_messages()?, genuine);
    assert!(!serde_json::to_string(&runtime.conversation()?)?.contains("Approx. context:"));
    Ok(())
}

// Existing D3/D4 tests remain offline; D5 tests supply synthetic reference passages explicitly.
async fn run_with_input(
    provider: Arc<dyn Provider>,
    model: ModelConfig,
    input: &mut impl BufRead,
    record_path: &Path,
) -> Result<()> {
    super::run_with_input(
        provider,
        model,
        input,
        record_path,
        async |_question: &str| Ok(Vec::new()),
    )
    .await
}
