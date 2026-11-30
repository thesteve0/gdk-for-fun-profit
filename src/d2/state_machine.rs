//! The SDK owns the inference/tool cycle; the application owns state and effects.
//! Teaching-first: keep composition visible here, in its introducing-demo module.

use std::sync::{Arc, Mutex};

use anyhow::{anyhow, bail, ensure, Context, Result};
use async_trait::async_trait;
use day_trader_tutor::{calculator, display_control::print_heading};
use oi_kit_agent::{
    inference::{
        InferenceEffect, InferenceRequestPreparer, InferenceRunner, PreparedInferenceRequest,
    },
    machine::{EffectHandler, MachineSession, SessionLoader, StateMachine, Step},
    operation::{Emitter, InferenceInput, MachineEffect},
    tool::{ToolOperation, ToolProvider},
};
use oi_kit_provider_types::{
    base::Provider,
    conversation::{
        message::{Message, MessageContentBlock},
        token_usage::ProviderUsage,
        Conversation,
    },
    model::ModelConfig,
};
use rmcp::model::{CallToolRequestParams, CallToolResult, ErrorData, Role, Tool};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::{
    d4::proposal::{self, LearningProposal},
    d6,
};
use serde_json::json;

const SESSION_ID: &str = "conversation";

pub(crate) async fn run_turn(
    provider: Arc<dyn Provider>,
    model: ModelConfig,
    runtime: &Runtime,
    system_prompt: &str,
    input: &str,
) -> Result<String> {
    runtime.append_user(input)?;
    let tools = ToolOperation::new().with_provider(Arc::new(Capabilities));
    run_machine(provider, model, runtime, system_prompt, tools).await
}

async fn run_machine(
    provider: Arc<dyn Provider>,
    model: ModelConfig,
    runtime: &Runtime,
    system_prompt: &str,
    tools: ToolOperation<Session>,
) -> Result<String> {
    let inference = InferenceRunner::new(provider, model)
        .with_request_preparer(Arc::new(Prompt(system_prompt.to_owned())));
    let cancel = CancellationToken::new();

    // Start at the top on each pass: pending tools, then inference with updated state.
    let machine = StateMachine::new(
        vec![
            Step::Operation(Arc::new(tools)),
            Step::Inference(Arc::new(inference)),
        ],
        cancel.clone(),
    );

    // The SDK assembles streaming chunks. D6 records the resulting effect batch,
    // not individual emitter messages; accepted effects still own display/state.
    let (tx, rx) = mpsc::unbounded_channel();
    drop(rx);
    let emit = Emitter::new(tx, cancel);
    let session = machine.run(runtime, SESSION_ID, &emit).await?;
    answer_text(&session.conversation)
}

// D4 summaries use the same completion checks, but no executable capabilities.
// This generated input never enters the learner's conversation or provenance.
pub(crate) async fn complete_text(
    provider: Arc<dyn Provider>,
    model: ModelConfig,
    system_prompt: &str,
    input: &str,
) -> Result<String> {
    let runtime = Runtime(Mutex::new(Session {
        conversation: Conversation::new_unvalidated([Message::user().with_text(input)]),
        ..Default::default()
    }));
    run_machine(
        provider,
        model,
        &runtime,
        system_prompt,
        ToolOperation::new(),
    )
    .await
}

struct Capabilities;

#[async_trait]
impl ToolProvider<Session> for Capabilities {
    async fn tools(&self, _session: &Session) -> Result<Vec<Tool>> {
        Ok(vec![
            calculator::tool_definition(),
            proposal::tool_definition(),
        ])
    }

    async fn call(
        &self,
        session: &Session,
        request_id: &str,
        call: CallToolRequestParams,
        _emit: &Emitter,
    ) -> Result<CallToolResult, ErrorData> {
        d6::record(
            "tool_started",
            json!({"id": request_id, "name": call.name, "arguments": call.arguments}),
        )
        .map_err(|_| ErrorData::internal_error("trace export failed", None))?;
        let result = if call.name == proposal::TOOL_NAME {
            let genuine = session
                .learner_messages
                .iter()
                .map(Message::as_concat_text)
                .collect::<Vec<_>>();
            proposal::prepare(call, &genuine)
        } else {
            calculator::execute_allowed_tool(&Ok(call))
        };
        let response = Message::user().with_tool_response(request_id, result.clone());
        d6::record(
            "tool_finished",
            d6::messages(&Conversation::new_unvalidated([response])),
        )
        .map_err(|_| ErrorData::internal_error("trace export failed", None))?;
        result
    }
}

struct Prompt(String);

#[async_trait]
impl InferenceRequestPreparer<Session> for Prompt {
    async fn prepare(
        &self,
        _session: &Session,
        conversation: &Conversation,
        input: InferenceInput,
    ) -> Result<PreparedInferenceRequest> {
        d6::request(&self.0, conversation, &input.tools)?;
        Ok(PreparedInferenceRequest {
            system_prompt: self.0.clone(),
            tools: input.tools,
            additional_messages: Vec::new(),
        })
    }
}

#[derive(Clone, Default)]
struct Session {
    conversation: Conversation,
    // Only append_user registers provenance; roles alone are insufficient.
    learner_messages: Vec<Message>,
}

impl MachineSession for Session {
    fn id(&self) -> &str {
        SESSION_ID
    }

    fn conversation(&self) -> Option<&Conversation> {
        Some(&self.conversation)
    }
}

// One selection's conversation. Each SDK pass loads a fresh snapshot.
#[derive(Default)]
pub(crate) struct Runtime(Mutex<Session>);

impl Runtime {
    fn append_user(&self, input: &str) -> Result<()> {
        let mut stored = self
            .0
            .lock()
            .map_err(|_| anyhow!("session lock poisoned"))?;
        let message = Message::user()
            .with_text(input)
            .with_generated_id_if_missing();
        stored.learner_messages.push(message.clone());
        stored.conversation.push(message);
        Ok(())
    }

    pub(crate) fn conversation(&self) -> Result<Conversation> {
        Ok(self
            .0
            .lock()
            .map_err(|_| anyhow!("session lock poisoned"))?
            .conversation
            .clone())
    }

    pub(crate) fn learner_messages(&self) -> Result<Vec<Message>> {
        Ok(self
            .0
            .lock()
            .map_err(|_| anyhow!("session lock poisoned"))?
            .learner_messages
            .clone())
    }

    pub(crate) fn proposals(&self) -> Result<Vec<LearningProposal>> {
        let stored = self
            .0
            .lock()
            .map_err(|_| anyhow!("session lock poisoned"))?;
        let genuine = stored
            .learner_messages
            .iter()
            .map(Message::as_concat_text)
            .collect::<Vec<_>>();
        proposal::completed_proposals(&stored.conversation, &genuine)
    }

    pub(crate) fn clear_history(&self) -> Result<()> {
        // Keep original learner statements outside model context for provenance.
        self.0
            .lock()
            .map_err(|_| anyhow!("session lock poisoned"))?
            .conversation = Conversation::default();
        Ok(())
    }
}

#[async_trait]
impl SessionLoader<Session> for Runtime {
    async fn load(&self, session_id: &str) -> Result<Session> {
        let stored = self
            .0
            .lock()
            .map_err(|_| anyhow!("session lock poisoned"))?;
        ensure!(session_id == stored.id(), "unknown session {session_id}");
        Ok(stored.clone())
    }
}

enum Effect {
    Message(Message),
    Usage(ProviderUsage),
}

impl From<Message> for Effect {
    fn from(message: Message) -> Self {
        Self::Message(message)
    }
}

impl InferenceEffect for Effect {
    fn record_usage(usage: ProviderUsage) -> Self {
        Self::Usage(usage)
    }
}

impl MachineEffect for Effect {
    fn ensure_message_ids(&mut self) {
        if let Self::Message(message) = self {
            *message = message.clone().with_generated_id_if_missing();
        }
    }
}

#[async_trait]
impl EffectHandler<Session, Effect> for Runtime {
    async fn apply_effects(
        &self,
        _session: &Session,
        effects: &mut [Effect],
        _emit: &Emitter,
    ) -> Result<()> {
        // alpha.15 can return partial messages alongside a provider error.
        // Reject the whole inference batch before any requests become executable.
        let received: Vec<_> = effects
            .iter()
            .filter_map(|effect| match effect {
                Effect::Message(message) => Some(message.clone()),
                _ => None,
            })
            .collect();
        let is_response = received
            .iter()
            .any(|message| message.role == Role::Assistant);
        let snapshot = d6::messages(&Conversation::new_unvalidated(received));
        if is_response {
            // The stream has ended (or failed); partial output is not acceptance.
            d6::record("response_received", snapshot.clone())?;
        }
        if let Err(error) = validate_response(effects) {
            d6::record(
                "effects_rejected",
                json!({"messages": snapshot, "reason": "completion_validation"}),
            )?;
            return Err(error);
        }
        d6::record("effects_accepted", json!({"messages": snapshot}))?;
        let mut stored = self
            .0
            .lock()
            .map_err(|_| anyhow!("session lock poisoned"))?;
        for effect in effects {
            if let Effect::Message(message) = effect {
                stored.conversation.push(message.clone());
                display_tools(message);
            }
        }
        Ok(())
    }
}

fn validate_response(effects: &[Effect]) -> Result<()> {
    let mut has_assistant_response = false;
    let mut finish_reasons = None;
    for effect in effects {
        match effect {
            Effect::Usage(usage) => finish_reasons = usage.finish_reasons.as_deref(),
            Effect::Message(message) => {
                if let Some(error) = message.error() {
                    bail!("provider response failed: {}", error.message);
                }
                ensure!(
                    !message.metadata.output_token_limit_reached,
                    "provider response reached its output limit"
                );
                has_assistant_response |= message.role == Role::Assistant;
            }
        }
    }
    if has_assistant_response {
        // This demo's configured backend uses OpenAI Chat Completions finish reasons.
        let reasons = finish_reasons.context("provider response has no completion evidence")?;
        ensure!(
            !reasons.is_empty()
                && reasons
                    .iter()
                    .all(|reason| matches!(reason.as_str(), "stop" | "tool_calls")),
            "provider response did not complete successfully: {reasons:?}"
        );
    }
    Ok(())
}

fn display_tools(message: &Message) {
    for block in &message.content {
        match block {
            MessageContentBlock::ToolRequest(request) => {
                print_heading(&format!("Tool request [{}]", request.id));
                println!("{}", request.to_readable_string());
            }
            MessageContentBlock::ToolResponse(response) => {
                print_heading(&format!("Tool result [{}]", response.id));
                match &response.tool_result {
                    Ok(result) => {
                        for content in &result.content {
                            if let Some(text) = content.as_text() {
                                println!("{}", text.text);
                            }
                        }
                    }
                    Err(error) => println!("Error: {}", error.message),
                }
            }
            _ => {}
        }
    }
}

fn answer_text(conversation: &Conversation) -> Result<String> {
    let mut answer = Vec::new();
    for message in conversation.user_visible_messages() {
        if message.role != Role::Assistant {
            answer.clear();
        } else {
            let text = message.as_concat_text();
            if !text.trim().is_empty() {
                answer.push(text);
            }
        }
    }
    ensure!(!answer.is_empty(), "provider returned no final text answer");
    Ok(answer.join("\n"))
}

#[cfg(test)]
mod tests;
