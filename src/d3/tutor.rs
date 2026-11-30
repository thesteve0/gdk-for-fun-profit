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
use serde_json::{json, Value};

use super::chooser::{choose_conversation, read_line, ConversationChoice};
use crate::{
    d2::state_machine::{run_turn, Runtime},
    d4::{
        command::{Learned, Mode},
        compaction, memory,
        proposal::{self, LearningProposal},
    },
    d5::Grounding,
    d6,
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
        &d6::record_path()?,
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
        let consent = choice == ConversationChoice::WithLearnings;
        d6::record(
            "selection",
            json!({"choice": if consent { 2 } else { 1 }, "read_consent": consent}),
        )?;
        let instructions = load_context()?;
        let mut saved_context = match memory::load_context(record_path, consent) {
            Ok(context) => context,
            Err(error) => {
                let _ = d6::record("failure", json!({"stage": "load_saved_context"}));
                return Err(error);
            }
        };
        if consent {
            d6::record(
                "saved_context_loaded",
                json!({"saved_context": saved_context}),
            )?;
        }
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
                Reply::Finish => {
                    d6::record("control", json!({"command": "/finish"}))?;
                    break; // Dropping this selection clears all of its context.
                }
                Reply::Quit => {
                    d6::record("control", json!({"command": "/quit"}))?;
                    return Ok(());
                }
                Reply::Empty => continue,
                Reply::UnknownCommand => {
                    d6::record("command_rejected", json!({"input": line}))?;
                    print_warning(
                        "Unknown command. Use /learned, /finish, or /quit with a forward slash.",
                    );
                    continue;
                }
                Reply::Learned(command) => {
                    let mode = match command.mode {
                        Mode::Continue => "continue",
                        Mode::Done => "done",
                    };
                    d6::record(
                        "learned_requested",
                        json!({"input": line, "mode": mode, "concept": command.concept}),
                    )?;
                    if runtime.conversation()?.is_empty() {
                        print_warning("Discuss something before using /learned.");
                        print_context_size(
                            &grounding.prompt(&instructions, &saved_context),
                            &runtime,
                        )?;
                        continue;
                    }
                    let summary = match compaction::summarize(
                        provider.clone(),
                        model.clone(),
                        &runtime,
                        &saved_context,
                        command.concept,
                        &approved_notes,
                    )
                    .await
                    {
                        Ok(summary) => summary,
                        Err(error) => {
                            let _ = d6::record("failure", json!({"stage": "summary"}));
                            return Err(error);
                        }
                    };
                    d6::record(
                        "summary_validated",
                        json!({"summary": summary, "mode": mode}),
                    )?;
                    let entry = match summary.record_entry(command.concept, &approved_notes) {
                        Ok(entry) => entry,
                        Err(error) => {
                            let _ = d6::record("failure", json!({"stage": "save_entry"}));
                            return Err(error);
                        }
                    };
                    d6::record(
                        "save_requested",
                        json!({
                            "mode": mode, "entry": entry,
                            "state": context_state(&instructions, &saved_context, &runtime, &approved_notes, &grounding)?,
                        }),
                    )?;

                    // This is the sole persistence path. No context is cleared before success.
                    let appended = match memory::append(record_path, &entry) {
                        Ok(appended) => appended,
                        Err(error) => {
                            let _ = d6::record("failure", json!({"stage": "save_append"}));
                            return Err(error);
                        }
                    };
                    if !appended {
                        d6::record(
                            "save_duplicate",
                            json!({
                                "mode": mode, "changed": false,
                                "state": context_state(&instructions, &saved_context, &runtime, &approved_notes, &grounding)?,
                            }),
                        )?;
                        print_status("That learning is already saved; discussion unchanged.");
                        print_context_size(
                            &grounding.prompt(&instructions, &saved_context),
                            &runtime,
                        )?;
                        continue;
                    }
                    // Complete the inherited state transition before any fallible trace export.
                    approved_notes.clear();
                    match command.mode {
                        Mode::Continue => {
                            runtime.clear_history()?;
                            saved_context = summary.context();
                            grounding.clear_active();
                        }
                        Mode::Done => {
                            runtime = Runtime::default();
                            saved_context.clear();
                            grounding = Grounding::default();
                        }
                    }
                    let followup = match command.mode {
                        Mode::Continue => CONTINUE,
                        Mode::Done => DONE,
                    };
                    d6::record(
                        "save_succeeded",
                        json!({
                            "mode": mode, "followup": followup,
                            "state": context_state(&instructions, &saved_context, &runtime, &approved_notes, &grounding)?,
                        }),
                    )?;
                    print_tutor(
                        followup,
                        &grounding.prompt(&instructions, &saved_context),
                        "",
                        &runtime,
                    )?;
                    continue;
                }
                Reply::Message(text) => text,
            };
            // Only genuine learner text reaches retrieval; private context is never the query.
            d6::record("learner_input", json!({"text": text}))?;
            d6::record("retrieval_started", json!({"query": text.trim()}))?;
            let passages = match retrieve(text.trim()).await {
                Ok(passages) => passages,
                Err(error) => {
                    let _ = d6::record("failure", json!({"stage": "retrieval"}));
                    return Err(error);
                }
            };
            let retrieved: Vec<_> = passages
                .iter()
                .map(|passage| {
                    json!({
                        "id": passage.id, "source_file": passage.source_file,
                        "page_start": passage.page_start, "page_end": passage.page_end,
                        "text": passage.text, "similarity": passage.similarity,
                    })
                })
                .collect();
            d6::record("retrieval_results", json!({"passages": retrieved}))?;
            grounding.replace(passages);
            let system_prompt = grounding.prompt(&instructions, &saved_context);
            d6::record(
                "grounding_selected",
                json!({"system_prompt": system_prompt}),
            )?;
            let answer = match run_turn(
                provider.clone(),
                model.clone(),
                &runtime,
                &system_prompt,
                text,
            )
            .await
            {
                Ok(answer) => answer,
                Err(error) => {
                    let _ = d6::record("failure", json!({"stage": "tutor_inference"}));
                    return Err(error);
                }
            };
            // Check every numbered citation before any final-answer prose is displayed.
            let footnotes = match grounding.footnotes(&answer) {
                Ok(footnotes) => footnotes,
                Err(error) => {
                    let _ = d6::record("citation_validation", json!({"rejected": true}));
                    return Err(error);
                }
            };
            d6::record("citation_validation", json!({"rejected": false}))?;
            d6::record(
                "tutor_completed",
                json!({"answer": answer, "footnotes": footnotes}),
            )?;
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
                let approved = proposal::approved(&answer);
                d6::record(
                    "proposal_approval",
                    json!({
                        "input": answer, "approved": approved, "proposal": note, "saved": false,
                    }),
                )?;
                match answer.trim() {
                    "/quit" => return Ok(()),
                    "/finish" => continue 'selections,
                    _ if approved => approved_notes.push(note),
                    _ => {}
                }
                d6::record(
                    "proposal_state",
                    json!({"approved_notes": approved_notes, "saved": false}),
                )?;
            }
        }
    }
    Ok(())
}

// Snapshot only in-memory state: tracing never reads the learner record itself.
fn context_state(
    instructions: &str,
    saved_context: &str,
    runtime: &Runtime,
    approved_notes: &[LearningProposal],
    grounding: &Grounding,
) -> Result<Value> {
    Ok(json!({
        "system_prompt": grounding.prompt(instructions, saved_context),
        "saved_context": saved_context,
        "history": d6::messages(&runtime.conversation()?),
        "learner_provenance": d6::messages(&Conversation::new_unvalidated(runtime.learner_messages()?)),
        "approved_notes": approved_notes,
    }))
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
