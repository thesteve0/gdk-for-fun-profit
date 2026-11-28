//! Teaching-first: chooser, learner turns, and explicit save boundaries stay visible.
//! D2 owns SDK execution; D4 owns saving/compaction; D5 supplies per-turn reference data.

use std::{
    fs,
    io::{self, BufRead},
    path::Path,
    sync::Arc,
};

use anyhow::{ensure, Context, Result};
use day_trader_tutor::rag::{retrieval, Passage};
use day_trader_tutor::{
    calculator,
    display_control::{
        print_heading, print_status, print_warning, stdout_color_enabled, styled, TextStyle,
    },
};
use oi_kit_provider_types::{base::Provider, conversation::Conversation, model::ModelConfig};
use serde_json::json;

use super::chooser::{choose_conversation, read_line, ConversationChoice};
use crate::{
    d2::state_machine::{run_turn, Runtime},
    d4::{
        command::{Learned, Mode},
        compaction, memory,
        proposal::{self, LearningProposal},
    },
    d5::Grounding,
};

const WELCOME: &str = "Welcome! What experience do you have with day-trading concepts, \
    and what would you like to understand?";
const CONTINUE: &str = "How should we explore this topic further?";
const DONE: &str = "Lesson saved to learnings and history cleared to start a new discussion. \
    To load the previous learning into the discussion please start a new session and select a session with previous learnings ";

pub async fn run(provider: Arc<dyn Provider>, model: ModelConfig) -> Result<()> {
    run_with_input(
        provider,
        model,
        &mut io::stdin().lock(),
        &memory::default_path(),
        retrieval::search,
    )
    .await
}

pub(crate) async fn run_with_input(
    provider: Arc<dyn Provider>,
    model: ModelConfig,
    input: &mut impl BufRead,
    record_path: &Path,
    mut retrieve: impl AsyncFnMut(&str) -> Result<Vec<Passage>>,
) -> Result<()> {
    'selections: while let Some(choice) = choose_conversation(input)? {
        let instructions = load_context()?;
        let mut saved_context =
            memory::load_context(record_path, choice == ConversationChoice::WithLearnings)?;
        if choice == ConversationChoice::WithLearnings && saved_context.is_empty() {
            print_status("No saved learnings yet; starting a new conversation.");
        }
        let mut runtime = Runtime::default();
        let mut approved_notes = Vec::<LearningProposal>::new();
        let mut grounding = Grounding::default();

        // Display only: neither a learner message nor model context.
        print_tutor(
            WELCOME,
            &grounding.prompt(&instructions, &saved_context),
            "",
            &runtime,
        )?;

        loop {
            let Some(line) = read_line(input, "Learner > ")? else {
                return Ok(());
            };
            let text = match reply_action(&line) {
                Reply::Finish => break, // Dropping this selection clears all of its context.
                Reply::Quit => return Ok(()),
                Reply::Empty => continue,
                Reply::UnknownCommand => {
                    print_warning(
                        "Unknown command. Use /learned, /finish, or /quit with a forward slash.",
                    );
                    continue;
                }
                Reply::Learned(command) => {
                    if runtime.conversation()?.is_empty() {
                        print_warning("Discuss something before using /learned.");
                        print_context_size(
                            &grounding.prompt(&instructions, &saved_context),
                            &runtime,
                        )?;
                        continue;
                    }
                    let summary = compaction::summarize(
                        provider.clone(),
                        model.clone(),
                        &runtime,
                        &saved_context,
                        command.concept,
                        &approved_notes,
                    )
                    .await?;
                    let entry = summary.record_entry(command.concept, &approved_notes)?;

                    // This is the sole persistence path. No context is cleared before success.
                    if !memory::append(record_path, &entry)? {
                        print_status("That learning is already saved; discussion unchanged.");
                        print_context_size(
                            &grounding.prompt(&instructions, &saved_context),
                            &runtime,
                        )?;
                        continue;
                    }
                    approved_notes.clear();
                    match command.mode {
                        Mode::Continue => {
                            runtime.clear_history()?;
                            saved_context = summary.context();
                            grounding.clear_active();
                            print_tutor(
                                CONTINUE,
                                &grounding.prompt(&instructions, &saved_context),
                                "",
                                &runtime,
                            )?;
                        }
                        Mode::Done => {
                            runtime = Runtime::default();
                            saved_context.clear();
                            grounding = Grounding::default();
                            print_tutor(
                                DONE,
                                &grounding.prompt(&instructions, &saved_context),
                                "",
                                &runtime,
                            )?;
                        }
                    }
                    continue;
                }
                Reply::Message(text) => text,
            };
            // Only genuine learner text reaches retrieval; private context is never the query.
            let passages = retrieve(text.trim()).await?;
            grounding.replace(passages);
            let system_prompt = grounding.prompt(&instructions, &saved_context);
            let answer = run_turn(
                provider.clone(),
                model.clone(),
                &runtime,
                &system_prompt,
                text,
            )
            .await?;
            // Check every numbered citation before any final-answer prose is displayed.
            let footnotes = grounding.footnotes(&answer)?;
            print_tutor(&answer, &system_prompt, &footnotes, &runtime)?;

            // A local yes queues a proposal; only a later /learned can save it.
            for note in runtime.proposals()? {
                if approved_notes.contains(&note) {
                    continue;
                }
                print_heading("Learning proposal (not saved)");
                println!(
                    "{}: {}\nLearner quotation: {}",
                    note.category.heading(),
                    note.note,
                    note.learner_quote
                );
                let Some(answer) = read_line(input, "Include in your next /learned? [y/N] > ")?
                else {
                    return Ok(());
                };
                match answer.trim() {
                    "/quit" => return Ok(()),
                    "/finish" => continue 'selections,
                    _ if proposal::approved(&answer) => approved_notes.push(note),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn load_context() -> Result<String> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/d3");
    let mut parts = Vec::new();
    for filename in ["tutor-contract.md", "getting-started-guidance.md"] {
        let text = fs::read_to_string(directory.join(filename))
            .with_context(|| format!("read tutor instructions {filename}"))?;
        ensure!(
            !text.trim().is_empty(),
            "tutor instructions {filename} are empty"
        );
        parts.push(text);
    }
    Ok(parts.join("\n\n"))
}

#[derive(Debug, PartialEq)]
enum Reply<'a> {
    Finish,
    Quit,
    Empty,
    UnknownCommand,
    Learned(Learned<'a>),
    Message(&'a str),
}

fn reply_action(input: &str) -> Reply<'_> {
    match input.trim() {
        "/finish" => Reply::Finish,
        "/quit" => Reply::Quit,
        "" => Reply::Empty,
        text => match Learned::parse(text) {
            Some(command) => Reply::Learned(command),
            None if text.starts_with(['/', '\\']) => Reply::UnknownCommand,
            None => Reply::Message(input),
        },
    }
}

fn print_tutor(
    answer: &str,
    system_prompt: &str,
    footnotes: &str,
    runtime: &Runtime,
) -> Result<()> {
    print_heading("Tutor");
    println!("{}", render_prose(answer));
    if !footnotes.is_empty() {
        println!("\n{footnotes}");
    }
    print_context_size(system_prompt, runtime)
}

fn print_context_size(system_prompt: &str, runtime: &Runtime) -> Result<()> {
    let tokens = approximate_context_tokens(system_prompt, &runtime.conversation()?);
    println!("{}", render_context_size(tokens, stdout_color_enabled()));
    Ok(())
}

pub(crate) fn approximate_context_tokens(
    system_prompt: &str,
    conversation: &Conversation,
) -> usize {
    let messages = conversation
        .agent_visible_messages()
        .into_iter()
        .map(|message| json!({"role": message.role, "content": message.content}))
        .collect::<Vec<_>>();
    let context = json!({
        "system": system_prompt,
        "messages": messages,
        "tools": [calculator::tool_definition(), proposal::tool_definition()],
    });
    // A local teaching estimate, not a tokenizer or provider-reported usage.
    // Count current model context only, not the separate provenance ledger.
    context.to_string().chars().count().div_ceil(4)
}

fn render_context_size(tokens: usize, color: bool) -> String {
    styled(
        &format!("Approx. context: ~{tokens} tokens"),
        TextStyle::Magenta,
        color,
    )
}

// Completed-answer presentation only, not a Markdown parser or a history rewrite.
fn render_prose(text: &str) -> String {
    text.lines()
        .map(|line| {
            let heading = line.trim_start_matches('#');
            let line = if heading.len() != line.len() {
                heading.strip_prefix(' ').unwrap_or(line)
            } else {
                line
            };
            let mut displayed = line.to_owned();
            for marker in ["**", "`", "*"] {
                displayed = without_marker_pairs(&displayed, marker);
            }
            displayed
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn without_marker_pairs(text: &str, marker: &str) -> String {
    let mut displayed = String::new();
    let mut remaining = text;
    while let Some((before, after)) = remaining.split_once(marker) {
        displayed.push_str(before);
        if let Some((inner, rest)) = after.split_once(marker) {
            if !inner.is_empty()
                && !inner.starts_with(char::is_whitespace)
                && !inner.ends_with(char::is_whitespace)
                && (marker == "`"
                    || (!before.ends_with(char::is_alphanumeric)
                        && !rest.starts_with(char::is_alphanumeric)))
            {
                displayed.push_str(inner);
                remaining = rest;
                continue;
            }
        }
        displayed.push_str(marker);
        remaining = after;
    }
    displayed.push_str(remaining);
    displayed
}

#[cfg(test)]
mod tests;
