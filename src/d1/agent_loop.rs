//! An application-owned conversation and calculator loop.

use anyhow::{bail, ensure, Context, Result};
use day_trader_tutor::{calculator, display_control::print_heading};
use futures_util::StreamExt;
use oi_kit_provider_types::{
    base::Provider,
    conversation::{
        message::{Message, MessageContentBlock},
        Conversation,
    },
    model::ModelConfig,
};

const ENTRY_PRICE: &str = "51.20";
const STOP_PRICE: &str = "50.70";
const SHARE_COUNT: u32 = 200;
const SYSTEM: &str = "Explain hypothetical educational calculations, not personalized financial \
    recommendations. You do not execute trades. Use the maximum_planned_loss tool for the \
    arithmetic. Explain that planned loss does not guarantee realized loss: fees, slippage, \
    gaps, and execution uncertainty matter.";

pub async fn run(provider: &dyn Provider, model: ModelConfig) -> Result<()> {
    let question = format!(
        "For a hypothetical long position with entry price ${ENTRY_PRICE}, stop price \
         ${STOP_PRICE}, and {SHARE_COUNT} shares, what is the maximum planned loss?"
    );
    print_heading("Question");
    println!("{question}");

    let mut history = Conversation::new([Message::user().with_text(question)])?;
    let tools = [calculator::tool_definition()];

    loop {
        let mut stream = provider
            .stream(&model, SYSTEM, history.messages(), &tools)
            .await?;

        // Receive the whole call before executing anything. The SDK assembles blocks.
        let mut response = Conversation::empty();
        let mut finish_reasons = None;
        while let Some(item) = stream.next().await {
            let (message, usage) = item?;
            if let Some(message) = message {
                response.push(message);
            }
            if let Some(usage) = usage {
                if usage.finish_reasons.is_some() {
                    finish_reasons = usage.finish_reasons;
                }
            }
        }

        // This demo's configured backend uses OpenAI-compatible finish reasons.
        let reasons = finish_reasons.context("provider response ended without a finish reason")?;
        ensure!(
            !reasons.is_empty()
                && reasons
                    .iter()
                    .all(|reason| matches!(reason.as_str(), "stop" | "tool_calls")),
            "provider response did not complete successfully: {reasons:?}"
        );
        for message in &response {
            ensure!(
                !message.metadata.output_token_limit_reached,
                "provider response reached its output limit"
            );
            if let Some(error) = message.error() {
                bail!("provider response failed: {}", error.message);
            }
        }
        history.extend(response.iter().cloned());

        let mut tool_results = Message::user();
        for message in &response {
            for block in &message.content {
                if let MessageContentBlock::ToolRequest(request) = block {
                    print_heading(&format!("Tool request [{}]", request.id));
                    println!("{}", request.to_readable_string());

                    let result = calculator::execute_allowed_tool(&request.tool_call);
                    print_heading(&format!("Tool result [{}]", request.id));
                    match &result {
                        Ok(result) => {
                            for content in &result.content {
                                if let Some(text) = content.as_text() {
                                    println!("{}", text.text);
                                }
                            }
                        }
                        Err(error) => println!("Error: {}", error.message),
                    }
                    tool_results = tool_results.with_tool_response(request.id.clone(), result);
                }
            }
        }

        if tool_results.content.is_empty() {
            let mut answer = Vec::new();
            for message in response.user_visible_messages() {
                let text = message.as_concat_text();
                if !text.trim().is_empty() {
                    answer.push(text);
                }
            }
            ensure!(
                !answer.is_empty(),
                "provider returned no answer or tool requests"
            );
            print_heading("Answer");
            println!("{}", answer.join("\n"));
            return Ok(());
        }

        history.push(tool_results);
    }
}
