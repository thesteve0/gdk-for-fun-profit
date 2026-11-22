//! Receive one response completely before the application may execute its tools.
//!
//! alpha.15 owns wire decoding and tool-argument assembly. Conversation::push
//! owns text/thinking/signature merging; this module does not duplicate either.

use futures::StreamExt;
use oi_kit_provider_types::{
    base::MessageStream,
    conversation::{
        message::{Message, MessageContentBlock},
        token_usage::ProviderUsage,
        Conversation,
    },
};
use std::io::{self, Write};

pub(crate) const MAX_TEXT_BYTES: usize = 64 * 1024;
pub(crate) const MAX_SDK_BYTES: usize = 256 * 1024;
pub(crate) const MAX_STREAM_ITEMS: usize = 2048;

#[derive(Default)]
pub(crate) struct ReceivedBudget {
    pub text_bytes: usize,
    pub sdk_bytes: usize,
    pub items: usize,
}

/// Limits are run-wide, not reset between inference calls.
impl ReceivedBudget {
    pub fn exhausted(&self) -> Option<&'static str> {
        if self.items >= MAX_STREAM_ITEMS {
            Some("received stream-item limit reached")
        } else if self.sdk_bytes >= MAX_SDK_BYTES {
            Some("received SDK-data limit reached")
        } else if self.text_bytes >= MAX_TEXT_BYTES {
            Some("received text/thinking limit reached")
        } else {
            None
        }
    }

    fn account(
        &mut self,
        message: &Option<Message>,
        usage: &Option<ProviderUsage>,
    ) -> Result<(), &'static str> {
        self.items += 1;
        if self.items > MAX_STREAM_ITEMS {
            return Err("received stream-item limit reached");
        }
        // Count without allocating another potentially large serialized payload.
        let mut counter = LimitedCounter(MAX_SDK_BYTES - self.sdk_bytes);
        let initial = counter.0;
        if serde_json::to_writer(&mut counter, &(message, usage)).is_err() {
            return Err("received SDK-data limit reached");
        }
        self.sdk_bytes += initial - counter.0;
        if let Some(message) = message {
            for block in &message.content {
                let bytes = match block {
                    MessageContentBlock::Text(text) => text.text.len(),
                    MessageContentBlock::Thinking(thinking) => thinking.thinking.len(),
                    _ => 0,
                };
                self.text_bytes = self.text_bytes.saturating_add(bytes);
                if self.text_bytes > MAX_TEXT_BYTES {
                    return Err("received text/thinking limit reached");
                }
            }
        }
        Ok(())
    }
}

struct LimitedCounter(usize);
impl Write for LimitedCounter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > self.0 {
            return Err(io::Error::other("SDK-data bound"));
        }
        self.0 -= bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) struct Response {
    pub conversation: Conversation,
    pub usage: Option<ProviderUsage>,
    pub token_limit: bool,
    fallback_id: String,
}

impl Response {
    pub fn new(round: usize) -> Self {
        Self {
            conversation: Conversation::empty(),
            usage: None,
            token_limit: false,
            fallback_id: format!("d1-response-{round}"),
        }
    }

    /// This accumulator lives outside the cancellable future, retaining received
    /// usage on interruption. Partial messages never cross the execution boundary.
    pub async fn receive(
        &mut self,
        mut stream: MessageStream,
        budget: &mut ReceivedBudget,
    ) -> Result<(), String> {
        while let Some(item) = stream.next().await {
            let (message, usage) = item.map_err(|_| "provider stream failed".to_string())?;
            budget.account(&message, &usage)?;
            if let Some(mut message) = message {
                // Reject before Conversation coalescing: equal IDs alone do not
                // prove equal roles, and merging must not mask a protocol error.
                if message.role != rmcp::model::Role::Assistant {
                    return Err("provider returned a non-assistant message".into());
                }
                self.token_limit |= message.metadata.output_token_limit_reached;
                // Conversation merges deltas only when IDs are present. Some
                // providers omit message IDs: give those deltas one call-local
                // ID, never a fresh ID per chunk. Tool request IDs stay untouched.
                if message.id.is_none() {
                    message.id = Some(self.fallback_id.clone());
                }
                self.conversation.push(message);
            }
            if let Some(usage) = usage {
                // SDK usage items are snapshots, not additive token deltas.
                self.usage = Some(usage);
            }
        }
        Ok(())
    }

    /// alpha.15's local OpenAI decoder may end at raw EOF. EOF alone therefore
    /// is not evidence of completion. Missing/unknown terminal status fails shut.
    pub fn check_finished(&self) -> Result<(), &'static str> {
        if self.token_limit {
            return Err("model output-token limit reached; response is incomplete");
        }
        let reasons = self
            .usage
            .as_ref()
            .and_then(|usage| usage.finish_reasons.as_ref())
            .filter(|reasons| !reasons.is_empty())
            .ok_or("no terminal finish status; response completeness is unknown")?;
        if reasons.iter().any(|reason| {
            !matches!(
                reason.as_str(),
                "stop" | "end_turn" | "tool_calls" | "tool_use"
            )
        }) {
            return Err("non-completing finish status; no tool may execute");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
