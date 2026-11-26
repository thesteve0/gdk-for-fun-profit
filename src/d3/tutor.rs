//! Teaching-first: the chooser and learner turns are visible here.
//! The inherited D2 module still owns composition, not an application model/tool loop.

use std::{fs, io, path::Path, sync::Arc};

use anyhow::{ensure, Context, Result};
use day_trader_tutor::display_control::print_heading;
use oi_kit_provider_types::{base::Provider, model::ModelConfig};

use super::chooser::{choose_lesson, read_line, LESSON_TITLE};
use crate::d2::state_machine::{run_turn, Runtime};

const WELCOME: &str = "Welcome! What experience do you have with day-trading concepts, \
    and what would you like to understand?";

pub async fn run(provider: Arc<dyn Provider>, model: ModelConfig) -> Result<()> {
    print_heading("Day-trading learning partner");
    println!("Education only; no personalized financial recommendations or trade execution.");
    let mut input = io::stdin().lock();
    while choose_lesson(&mut input)? {
        let system_prompt = load_context()?;
        let runtime = Runtime::default();
        print_heading(LESSON_TITLE);
        println!("/finish returns to the chooser with a fresh conversation; /quit exits.");

        // Display only: neither a learner message nor model context.
        print_tutor(WELCOME);

        loop {
            let Some(line) = read_line(&mut input, "Learner > ")? else {
                return Ok(());
            };
            let text = match reply_action(&line) {
                Reply::Finish => break,
                Reply::Quit => return Ok(()),
                Reply::Empty => continue,
                Reply::Message(text) => text,
            };
            let answer = run_turn(
                provider.clone(),
                model.clone(),
                &runtime,
                &system_prompt,
                text,
            )
            .await?;
            print_tutor(&answer);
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
    Message(&'a str),
}

fn reply_action(input: &str) -> Reply<'_> {
    match input.trim() {
        "/finish" => Reply::Finish,
        "/quit" => Reply::Quit,
        "" => Reply::Empty,
        _ => Reply::Message(input),
    }
}

fn print_tutor(answer: &str) {
    print_heading("Tutor");
    println!("{}", render_prose(answer));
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
