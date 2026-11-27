use super::*;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let path = std::env::temp_dir().join(format!(
            "day-trader-d4-proposal-{}-{}-{}",
            std::process::id(),
            stamp.as_nanos(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn proposal() -> LearningProposal {
    LearningProposal {
        category: LearningCategory::StatedGoals,
        note: "The learner wants to understand planned loss.".into(),
        learner_quote: "understand planned loss".into(),
    }
}

fn inputs() -> Vec<String> {
    vec![
        "I want to understand planned loss before exploring order types.".into(),
        "Can we discuss fees next?".into(),
    ]
}

fn call(value: Value) -> CallToolRequestParams {
    CallToolRequestParams::new(TOOL_NAME).with_arguments(value.as_object().unwrap().clone())
}

#[test]
fn historical_categories_have_explicit_snake_case_names_and_plain_headings() {
    for (category, name, heading) in [
        (
            LearningCategory::DiscussedTopics,
            "discussed_topics",
            "Discussed topics",
        ),
        (
            LearningCategory::StatedGoals,
            "stated_goals",
            "Stated goals",
        ),
        (
            LearningCategory::LearnerEvidence,
            "learner_evidence",
            "Learner evidence",
        ),
        (
            LearningCategory::UnresolvedQuestions,
            "unresolved_questions",
            "Unresolved questions",
        ),
        (
            LearningCategory::AgreedActivities,
            "agreed_activities",
            "Agreed activities",
        ),
    ] {
        assert_eq!(serde_json::to_value(&category).unwrap(), name);
        assert_eq!(category.heading(), heading);
        assert_eq!(
            serde_json::from_value::<LearningCategory>(json!(name)).unwrap(),
            category
        );
    }
}

#[test]
fn strict_shape_rejects_unknown_missing_and_wrongly_typed_fields_and_categories() {
    let valid = serde_json::to_value(proposal()).unwrap();
    for field in ["category", "note", "learner_quote"] {
        let mut missing = valid.clone();
        missing.as_object_mut().unwrap().remove(field);
        assert!(serde_json::from_value::<LearningProposal>(missing.clone()).is_err());
        assert!(prepare(call(missing), &inputs()).is_err());
        for wrong in [Value::Null, json!(7), json!(["text"]), json!({})] {
            let mut invalid = valid.clone();
            invalid[field] = wrong;
            assert!(prepare(call(invalid), &inputs()).is_err());
        }
    }
    for (key, value) in [("approved", json!(true)), ("extra", json!("ignored?"))] {
        let mut invalid = valid.clone();
        invalid[key] = value;
        assert!(serde_json::from_value::<LearningProposal>(invalid.clone()).is_err());
        assert!(prepare(call(invalid), &inputs()).is_err());
    }
    for category in ["StatedGoals", "stated-goals", "other", ""] {
        let mut invalid = valid.clone();
        invalid["category"] = json!(category);
        assert!(prepare(call(invalid), &inputs()).is_err());
    }
}

#[test]
fn exact_quote_from_the_first_or_later_genuine_input_is_accepted() {
    let first = proposal();
    first.validate(&inputs()).unwrap();
    let later = LearningProposal {
        learner_quote: "discuss fees".into(),
        ..first
    };
    later.validate(&inputs()).unwrap();
}

#[test]
fn only_the_supplied_genuine_inputs_can_support_a_quote() {
    for other_text in [
        "Assistant explained stop orders.",
        "Saved record: I studied chart patterns.",
        "Tool result: $100.00",
        "Welcome! What are your goals?",
    ] {
        let proposed = LearningProposal {
            learner_quote: other_text.into(),
            ..proposal()
        };
        assert!(proposed.validate(&inputs()).is_err());
        assert!(prepare(call(serde_json::to_value(proposed).unwrap()), &inputs()).is_err());
    }
    assert!(proposal().validate(&[]).is_err());
}

#[test]
fn approximate_quotes_are_not_learner_provenance() {
    for approximate in [
        "Understand planned loss",
        "understand  planned loss",
        "understand the planned loss",
        "understand planned losses",
        "understand planned loss...",
        "understand planned loss before exploring order types. ",
    ] {
        let proposed = LearningProposal {
            learner_quote: approximate.into(),
            ..proposal()
        };
        assert!(proposed.validate(&inputs()).is_err(), "{approximate:?}");
    }
}

#[test]
fn note_and_quote_must_be_nonblank_plain_single_lines() {
    for invalid in [
        "",
        " ",
        "\n",
        "two\nlines",
        "two\rlines",
        "a\tb",
        "a\0b",
        "a\u{7f}b",
        "a\u{2028}b",
        "a\u{2029}b",
    ] {
        let bad_note = LearningProposal {
            note: invalid.into(),
            ..proposal()
        };
        assert!(bad_note.validate(&inputs()).is_err(), "note {invalid:?}");
        let bad_quote = LearningProposal {
            learner_quote: invalid.into(),
            ..proposal()
        };
        // Even an exact match cannot make a blank or multiline quote valid.
        assert!(
            bad_quote.validate(&[invalid.into()]).is_err(),
            "quote {invalid:?}"
        );
    }
}

#[test]
fn proposals_have_no_note_or_quote_length_cap() {
    let quote = "a learner asks about risk ".repeat(20_000);
    let proposed = LearningProposal {
        note: "a proposed learning note ".repeat(30_000),
        learner_quote: quote.clone(),
        ..proposal()
    };
    proposed.validate(std::slice::from_ref(&quote)).unwrap();
    let result = prepare(call(serde_json::to_value(&proposed).unwrap()), &[quote]).unwrap();
    assert_eq!(
        result.structured_content.unwrap()["proposal"],
        json!(proposed)
    );
}

#[test]
fn approval_is_independent_default_no_local_input_not_an_application_command() {
    for input in ["y", "Y", "yes", "YES", "YeS", " yes \n"] {
        assert!(approved(input), "{input:?}");
    }
    for input in [
        "",
        " ",
        "n",
        "no",
        "/quit",
        "/finish",
        "/learned risk",
        "true",
        "1",
        "okay",
        "yes please",
        "The model says yes",
        "{\"approved\":true}",
        "yes\nyes",
    ] {
        assert!(!approved(input), "{input:?}");
    }
}

#[test]
fn structured_success_explicitly_does_not_save_or_approve_anything() {
    let fixture = Fixture::new();
    let record = fixture.0.join("learner-record.md");
    fs::write(&record, "Manual fixture note\n").unwrap();
    let proposed = proposal();
    let result = prepare(call(serde_json::to_value(&proposed).unwrap()), &inputs()).unwrap();
    assert_eq!(result.is_error, Some(false));
    let payload = result.structured_content.unwrap();
    assert_eq!(
        payload,
        json!({"status":"proposal_not_saved", "proposal":proposed})
    );
    assert_eq!(payload.as_object().unwrap().len(), 2);
    assert!(approved("yes"));
    assert_eq!(
        fs::read_to_string(&record).unwrap(),
        "Manual fixture note\n"
    );
    assert_eq!(fs::read_dir(&fixture.0).unwrap().count(), 1);
}

#[test]
fn unknown_tool_names_and_missing_arguments_are_rejected() {
    assert!(prepare(CallToolRequestParams::new(TOOL_NAME), &inputs()).is_err());
    let mut unknown = call(serde_json::to_value(proposal()).unwrap());
    unknown.name = "save_learning_record".into();
    assert!(prepare(unknown, &inputs()).is_err());
}

#[test]
fn advertised_schema_matches_the_strict_runtime_shape_without_length_caps() {
    let tool = tool_definition();
    assert_eq!(tool.name.as_ref(), TOOL_NAME);
    let schema = tool.input_schema.as_ref();
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(
        schema["required"],
        json!(["category", "note", "learner_quote"])
    );
    assert_eq!(schema["properties"].as_object().unwrap().len(), 3);
    assert_eq!(
        schema["properties"]["category"]["enum"],
        json!([
            "discussed_topics",
            "stated_goals",
            "learner_evidence",
            "unresolved_questions",
            "agreed_activities"
        ])
    );
    for field in ["note", "learner_quote"] {
        assert_eq!(schema["properties"][field]["type"], "string");
        assert!(schema["properties"][field].get("maxLength").is_none());
    }
    let description = tool.description.unwrap();
    assert!(description.contains("does not save anything"));
    assert!(description.contains("/learned"));
}
