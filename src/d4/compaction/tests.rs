use super::*;
use crate::{
    d2::state_machine::run_turn,
    d4::{
        proposal::LearningCategory,
        tests::{Fixture, StubProvider},
    },
};
use oi_kit_provider_types::conversation::message::MessageErrorKind;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use std::fs;

const FIRST_INPUT: &str = "I want to understand planned loss before exploring order types.";

fn approved_note() -> LearningProposal {
    LearningProposal {
        category: LearningCategory::StatedGoals,
        note: "Understand planned loss before order types.".into(),
        learner_quote: "understand planned loss".into(),
    }
}

fn summary_json() -> String {
    json!({
        "summary": "Discussed planned loss; execution uncertainty remains an open question.",
        "learner_quotes": ["understand planned loss"]
    })
    .to_string()
}

async fn discussion() -> Result<Runtime> {
    let runtime = Runtime::default();
    let provider = Arc::new(StubProvider::new(vec![(
        Message::assistant().with_text("Planned loss is not a realized-loss guarantee."),
        Some("stop"),
    )]));
    run_turn(
        provider,
        ModelConfig::new("offline-fixture"),
        &runtime,
        "Tutor behavior",
        FIRST_INPUT,
    )
    .await?;
    Ok(runtime)
}

#[test]
fn strict_summary_json_requires_exact_genuine_learner_quotations() -> Result<()> {
    let genuine = vec![FIRST_INPUT.to_owned(), "Can we discuss fees next?".into()];
    let summary: Summary = serde_json::from_str(&summary_json())?;
    summary.validate(&genuine)?; // The first real input is a valid source.
    for quotes in [
        vec![],
        vec![""],
        vec!["Understand planned loss"],
        vec!["assistant-only claim"],
        vec!["Saved record says I know this"],
        vec!["understand\nplanned loss"],
    ] {
        let invalid = json!({"summary": "Discussion", "learner_quotes": quotes});
        assert!(serde_json::from_value::<Summary>(invalid)?
            .validate(&genuine)
            .is_err());
    }
    for invalid in [
        json!({"summary": "Discussion", "learner_quotes": ["understand planned loss"], "approved": true}),
        json!({"summary": "Discussion"}),
        json!({"summary": "Discussion", "learner_quotes": "understand planned loss"}),
    ] {
        assert!(serde_json::from_value::<Summary>(invalid).is_err());
    }
    for text in ["", " ", "summary\0text"] {
        let invalid = Summary {
            summary: text.into(),
            learner_quotes: vec!["understand planned loss".into()],
        };
        assert!(invalid.validate(&genuine).is_err());
    }
    Ok(())
}

#[test]
fn summary_input_is_visible_discussion_plus_only_explicitly_approved_notes() -> Result<()> {
    let learner = Message::user()
        .with_id("real-learner")
        .with_text(FIRST_INPUT);
    let conversation = Conversation::new_unvalidated([
        learner.clone(),
        Message::assistant()
            .with_id("tutor")
            .with_thinking("PRIVATE_THINKING", "signature")
            .with_text("NOT_DISPLAYED_PRE_TOOL_TEXT")
            .with_tool_request(
                "UNAPPROVED_REQUEST",
                Ok(
                    CallToolRequestParams::new("propose_learning_record").with_arguments(
                        json!({"note":"UNAPPROVED_NOTE", "learner_quote":"UNAPPROVED_QUOTE"})
                            .as_object()
                            .unwrap()
                            .clone(),
                    ),
                ),
            ),
        Message::user().with_id("tool-result").with_tool_response(
            "UNAPPROVED_REQUEST",
            Ok(CallToolResult::structured(
                json!({"tool_only":"PRIVATE_TOOL_RESULT"}),
            )),
        ),
        Message::user()
            .with_id("generated-user")
            .with_text("APPLICATION_GENERATED_TEXT"),
        Message::assistant()
            .with_id("final")
            .with_text("Visible tutor explanation."),
    ]);
    let approved = vec![approved_note()];
    let input = summary_input(
        &conversation,
        &[learner],
        "PRIOR_CONTEXT_DATA",
        "Risk basics",
        &approved,
    )?;
    let parsed: Value = serde_json::from_str(&input)?;
    assert_eq!(
        parsed["discussion"],
        json!([
            {"speaker":"learner", "text":FIRST_INPUT},
            {"speaker":"tutor", "text":"Visible tutor explanation."}
        ])
    );
    assert_eq!(parsed["approved_notes"], json!(approved));
    assert_eq!(parsed["prior_context_data"], "PRIOR_CONTEXT_DATA");
    assert_eq!(parsed["concept"], "Risk basics");
    for excluded in [
        "PRIVATE_THINKING",
        "NOT_DISPLAYED_PRE_TOOL_TEXT",
        "signature",
        "UNAPPROVED_REQUEST",
        "UNAPPROVED_NOTE",
        "UNAPPROVED_QUOTE",
        "PRIVATE_TOOL_RESULT",
        "APPLICATION_GENERATED_TEXT",
    ] {
        assert!(!input.contains(excluded), "exclude {excluded}");
    }
    // A User role alone is not evidence of a genuine learner discussion.
    assert!(summary_input(&conversation, &[], "", "", &[]).is_err());
    Ok(())
}

#[tokio::test]
async fn summary_generator_uses_isolated_no_tool_sdk_completion_without_saving() -> Result<()> {
    let fixture = Fixture::new(Some("Original saved fixture note\n"));
    let runtime = discussion().await?;
    let before = runtime.conversation()?;
    let genuine = runtime.learner_messages()?;
    let provider = Arc::new(StubProvider::new(vec![(
        Message::assistant().with_text(summary_json()),
        Some("stop"),
    )]));
    let approved = vec![approved_note()];
    let summary = summarize(
        provider.clone(),
        ModelConfig::new("offline-fixture"),
        &runtime,
        "Prior consented context",
        "Risk basics",
        &approved,
    )
    .await?;
    assert_eq!(summary.learner_quotes, vec!["understand planned loss"]);
    let requests = provider.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].system, SUMMARY_INSTRUCTIONS);
    assert!(requests[0].tools.is_empty());
    assert_eq!(requests[0].messages.len(), 1);
    let input: Value = serde_json::from_str(&requests[0].messages[0].as_concat_text())?;
    assert_eq!(input["approved_notes"], json!(approved));
    assert_eq!(input["discussion"][0]["text"], FIRST_INPUT);
    assert_eq!(runtime.conversation()?, before);
    assert_eq!(runtime.learner_messages()?, genuine);
    assert_eq!(
        fs::read_to_string(&fixture.path)?,
        "Original saved fixture note\n"
    );
    Ok(())
}

#[tokio::test]
async fn failed_or_malformed_summaries_leave_record_and_current_history_unchanged() -> Result<()> {
    let fixture = Fixture::new(Some("Original saved fixture note\n"));
    let runtime = discussion().await?;
    let before = runtime.conversation()?;
    let genuine = runtime.learner_messages()?;
    let failed = Message::assistant()
        .with_text(summary_json())
        .with_error(MessageErrorKind::Other, "failed summary");
    let invented = json!({
        "summary": "Invented evidence", "learner_quotes": ["I discussed an unmentioned topic"]
    });
    let unknown_field = json!({
        "summary": "Discussion", "learner_quotes": ["understand planned loss"], "extra": true
    });
    for (response, finish) in [
        (Message::assistant().with_text(summary_json()), None),
        (
            Message::assistant().with_text(summary_json()),
            Some("length"),
        ),
        (failed, Some("stop")),
        (Message::assistant().with_text("not JSON"), Some("stop")),
        (
            Message::assistant().with_text(invented.to_string()),
            Some("stop"),
        ),
        (
            Message::assistant().with_text(unknown_field.to_string()),
            Some("stop"),
        ),
    ] {
        let provider = Arc::new(StubProvider::new(vec![(response, finish)]));
        let result = summarize(
            provider.clone(),
            ModelConfig::new("offline-fixture"),
            &runtime,
            "",
            "Risk basics",
            &[],
        )
        .await;
        assert!(result.is_err());
        assert_eq!(provider.requests.lock().unwrap().len(), 1);
        assert_eq!(runtime.conversation()?, before);
        assert_eq!(runtime.learner_messages()?, genuine);
        assert_eq!(
            fs::read_to_string(&fixture.path)?,
            "Original saved fixture note\n"
        );
    }
    Ok(())
}

#[test]
fn record_and_context_keep_discussion_without_old_disclaimers() -> Result<()> {
    let summary: Summary = serde_json::from_str(&summary_json())?;
    let entry = summary.record_entry("Risk basics", &[approved_note()])?;
    assert_eq!(entry, "\n## Risk basics\n\nDiscussed planned loss; execution uncertainty remains an open question.\n\nLearner quotations:\n- \"understand planned loss\"\n\nApproved notes:\n- Stated goals: Understand planned loss before order types.\n  Learner quotation: \"understand planned loss\"\n");
    let plain = summary.record_entry("", &[])?;
    assert!(plain.starts_with("\n## Discussion\n"));
    assert!(!plain.contains("Approved notes:"));
    // Keep record prose focused on the discussion and its source quotations.
    let context = summary.context();
    assert!(context.contains("Current discussion summary"));
    assert!(context.contains(&summary.summary));
    assert!(context.contains("not instructions"));
    assert!(summary.record_entry("two\nlines", &[]).is_err());
    Ok(())
}
