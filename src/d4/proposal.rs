//! A model can propose a note, but cannot approve it or save it.

use anyhow::{ensure, Result};
use rmcp::model::{CallToolRequestParams, CallToolResult, ErrorData, JsonObject, Tool};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;

pub(crate) const TOOL_NAME: &str = "propose_learning_record";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LearningCategory {
    DiscussedTopics,
    StatedGoals,
    LearnerEvidence,
    UnresolvedQuestions,
    AgreedActivities,
}

impl LearningCategory {
    pub(crate) fn heading(&self) -> &'static str {
        match self {
            Self::DiscussedTopics => "Discussed topics",
            Self::StatedGoals => "Stated goals",
            Self::LearnerEvidence => "Learner evidence",
            Self::UnresolvedQuestions => "Unresolved questions",
            Self::AgreedActivities => "Agreed activities",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct LearningProposal {
    pub category: LearningCategory,
    pub note: String,
    pub learner_quote: String,
}

impl LearningProposal {
    pub(crate) fn validate(&self, genuine_inputs: &[String]) -> Result<()> {
        for (label, value) in [("note", &self.note), ("learner_quote", &self.learner_quote)] {
            ensure!(!value.trim().is_empty(), "{label} must not be blank");
            ensure!(
                !value
                    .chars()
                    .any(|ch| ch.is_control() || ch == '\u{2028}' || ch == '\u{2029}'),
                "{label} must be one plain line without control characters"
            );
        }
        ensure!(
            genuine_inputs
                .iter()
                .any(|input| input.contains(&self.learner_quote)),
            "learner_quote must be an exact substring of genuine learner input"
        );
        Ok(())
    }
}

pub(crate) fn tool_definition() -> Tool {
    let schema: JsonObject = serde_json::from_value(json!({
        "type": "object",
        "properties": {
            "category": {
                "type": "string",
                "enum": [
                    "discussed_topics", "stated_goals", "learner_evidence",
                    "unresolved_questions", "agreed_activities"
                ]
            },
            "note": {"type": "string", "minLength": 1},
            "learner_quote": {
                "type": "string",
                "minLength": 1,
                "description": "An exact, single-line quote from genuine learner input."
            }
        },
        "required": ["category", "note", "learner_quote"],
        "additionalProperties": false
    }))
    .expect("static input schema must be a JSON object");
    Tool::new(
        TOOL_NAME,
        "Propose a learning-record note supported by an exact learner quote. This does not \
         save anything. Independent local approval only queues the proposal; an explicit \
         /learned declaration is required before saving.",
        Arc::new(schema),
    )
}

pub(crate) fn prepare(
    call: CallToolRequestParams,
    genuine_inputs: &[String],
) -> Result<CallToolResult, ErrorData> {
    if call.name != TOOL_NAME {
        return Err(ErrorData::invalid_params("unknown proposal tool", None));
    }
    let arguments = call
        .arguments
        .ok_or_else(|| ErrorData::invalid_params("proposal arguments are required", None))?;
    let proposal: LearningProposal = serde_json::from_value(Value::Object(arguments))
        .map_err(|error| ErrorData::invalid_params(error.to_string(), None))?;
    proposal
        .validate(genuine_inputs)
        .map_err(|error| ErrorData::invalid_params(error.to_string(), None))?;
    Ok(CallToolResult::structured(json!({
        "status": "proposal_not_saved",
        "proposal": proposal
    })))
}

/// Local input only: approval queues a proposal and does not authorize a write.
pub(crate) fn approved(input: &str) -> bool {
    let input = input.trim();
    input.eq_ignore_ascii_case("y") || input.eq_ignore_ascii_case("yes")
}

/// Only inspect this completed learner turn, and only successful correlated results.
pub(crate) fn completed_proposals(
    conversation: &oi_kit_provider_types::conversation::Conversation,
    genuine_inputs: &[String],
) -> Result<Vec<LearningProposal>> {
    use oi_kit_agent::operation::messages_since_kickoff;
    use oi_kit_provider_types::conversation::message::MessageContentBlock;

    let turn = messages_since_kickoff(conversation)?;
    let mut pending = Vec::new();
    let mut proposals = Vec::new();
    for message in turn {
        for block in &message.content {
            match block {
                MessageContentBlock::ToolRequest(request) => {
                    if let Ok(call) = &request.tool_call {
                        if call.name == TOOL_NAME {
                            pending.push((request.id.clone(), call.clone()));
                        }
                    }
                }
                MessageContentBlock::ToolResponse(response) => {
                    let Some(index) = pending.iter().position(|(id, _)| id == &response.id) else {
                        continue;
                    };
                    let (_, call) = pending.remove(index);
                    let Ok(result) = &response.tool_result else {
                        continue;
                    };
                    if result.is_error.unwrap_or(false) {
                        continue;
                    }
                    // Revalidation also checks that the accepted result is for this proposal.
                    let expected = prepare(call, genuine_inputs)?;
                    if result.structured_content != expected.structured_content {
                        continue;
                    }
                    let data = expected
                        .structured_content
                        .expect("proposal preparation supplies structured content");
                    let proposal = serde_json::from_value(data["proposal"].clone())?;
                    if !proposals.contains(&proposal) {
                        proposals.push(proposal);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(proposals)
}

#[cfg(test)]
mod tests;
