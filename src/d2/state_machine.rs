//! The SDK owns the inference/tool cycle; the application owns state and effects.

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

const ENTRY_PRICE: &str = "51.20";
const STOP_PRICE: &str = "50.70";
const SHARE_COUNT: u32 = 200;
const SESSION_ID: &str = "demo-2";
const SYSTEM: &str = "Explain hypothetical educational calculations, not personalized financial \
    recommendations. You do not execute trades. Use the maximum_planned_loss tool for the \
    arithmetic. Explain that planned loss does not guarantee realized loss: fees, slippage, \
    gaps, and execution uncertainty matter.";

pub async fn run(provider: Arc<dyn Provider>, model: ModelConfig) -> Result<()> {
    let question = format!(
        "For a hypothetical long position with entry price ${ENTRY_PRICE}, stop price \
         ${STOP_PRICE}, and {SHARE_COUNT} shares, what is the maximum planned loss?"
    );
    print_heading("Question");
    println!("{question}");

    let runtime = Runtime(Mutex::new(Session {
        conversation: Conversation::new([Message::user().with_text(question)])?,
    }));
    let tools = ToolOperation::new().with_provider(Arc::new(Calculator));
    let inference = InferenceRunner::new(provider, model).with_request_preparer(Arc::new(Prompt));
    let cancel = CancellationToken::new();

    // Start at the top on each pass: pending tools, then inference with updated state.
    let machine = StateMachine::new(
        vec![
            Step::Operation(Arc::new(tools)),
            Step::Inference(Arc::new(inference)),
        ],
        cancel.clone(),
    );

    // The SDK requires an emitter. Display accepted effects, not provisional events.
    let (tx, rx) = mpsc::unbounded_channel();
    drop(rx);
    let emit = Emitter::new(tx, cancel);
    let session = machine.run(&runtime, SESSION_ID, &emit).await?;

    let answer = answer_text(&session.conversation)?;
    print_heading("Answer");
    println!("{answer}");
    Ok(())
}

struct Calculator;

#[async_trait]
impl ToolProvider<Session> for Calculator {
    async fn tools(&self, _session: &Session) -> Result<Vec<Tool>> {
        Ok(vec![calculator::tool_definition()])
    }

    async fn call(
        &self,
        _session: &Session,
        _request_id: &str,
        call: CallToolRequestParams,
        _emit: &Emitter,
    ) -> Result<CallToolResult, ErrorData> {
        calculator::execute_allowed_tool(&Ok(call))
    }
}

struct Prompt;

#[async_trait]
impl InferenceRequestPreparer<Session> for Prompt {
    async fn prepare(
        &self,
        _session: &Session,
        _conversation: &Conversation,
        input: InferenceInput,
    ) -> Result<PreparedInferenceRequest> {
        Ok(PreparedInferenceRequest {
            system_prompt: SYSTEM.to_owned(),
            tools: input.tools,
            additional_messages: Vec::new(),
        })
    }
}

#[derive(Clone)]
struct Session {
    conversation: Conversation,
}

impl MachineSession for Session {
    fn id(&self) -> &str {
        SESSION_ID
    }

    fn conversation(&self) -> Option<&Conversation> {
        Some(&self.conversation)
    }
}

// One session, held only for this run. Each SDK pass loads a fresh snapshot.
struct Runtime(Mutex<Session>);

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
        validate_response(effects)?;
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
