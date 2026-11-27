//! Ordinary line input; selecting saved learnings is explicit reading consent.

use std::io::{self, BufRead, Write};

use day_trader_tutor::display_control::{
    print_heading, print_warning, stdout_color_enabled, styled, TextStyle,
};

pub(super) const LESSON_TITLE: &str = "Getting started in day trading";

const COMMANDS: &str = "Commands are handled between turns, not while a response is running.

Available commands:

/learned [concept]
    Same as /learned continue [concept].

/learned continue [concept]
    Summarize the discussion, append the summary to saved learnings,
    and replace discussion history with that summary to continue.

/learned done [concept]
    Summarize the discussion, append the summary to saved learnings,
    and clear discussion context for a new discussion.
    To reload saved learnings, return to this chooser and select 2.

[concept] is optional; omit the brackets when supplying a concept.

/finish
    Return to this chooser without saving anything new.

/quit
    Exit without saving anything new.

Please choose:
1. New conversation without saved learnings
2. New conversation with saved learnings

Option 2 loads saved learnings into the tutor's context.
Both options start with fresh conversation history.
In either mode, only /learned saves new learnings.";

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ConversationChoice {
    Fresh,
    WithLearnings,
}

pub(super) fn choose_conversation(
    input: &mut impl BufRead,
) -> io::Result<Option<ConversationChoice>> {
    print_heading("Day-trading learning partner");
    println!("Education only; no personalized financial recommendations or trade execution.\n");
    println!("{LESSON_TITLE}\n{COMMANDS}\n");
    loop {
        let Some(choice) = read_line(input, "Choice > ")? else {
            return Ok(None);
        };
        match choice.trim() {
            "1" => return Ok(Some(ConversationChoice::Fresh)),
            "2" => return Ok(Some(ConversationChoice::WithLearnings)),
            "/quit" => return Ok(None),
            _ => print_warning("Choose 1, 2, or /quit."),
        }
    }
}

pub(super) fn read_line(input: &mut impl BufRead, prompt: &str) -> io::Result<Option<String>> {
    print!(
        "{}",
        styled(prompt, TextStyle::Blue, stdout_color_enabled())
    );
    io::stdout().flush()?;
    let mut line = String::new();
    if input.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim_end_matches(['\r', '\n']).to_owned()))
}

#[cfg(test)]
mod tests;
