//! A line-based chooser for the one authored lesson; no raw terminal mode.

use std::io::{self, BufRead, Write};

use day_trader_tutor::display_control::{
    print_heading, print_warning, stdout_color_enabled, styled, TextStyle,
};

pub(super) const LESSON_TITLE: &str = "Getting started in day trading";

pub(super) fn choose_lesson(input: &mut impl BufRead) -> io::Result<bool> {
    print_heading("\nChoose a lesson:");
    println!("1. {LESSON_TITLE}\n/quit to exit");
    loop {
        let Some(choice) = read_line(input, "Choice > ")? else {
            return Ok(false);
        };
        match choice.trim() {
            "1" => return Ok(true),
            "/quit" => return Ok(false),
            _ => print_warning("Choose 1 or /quit."),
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
