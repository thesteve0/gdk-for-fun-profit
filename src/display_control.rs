//! Shared terminal display controls, independent of demo-specific rendering.
//! Never put ANSI escapes in application or provider data.

use std::{
    env,
    io::{self, IsTerminal},
};
// Terminal styling is presentation only; redirected transcripts contain no ANSI codes.
#[derive(Clone, Copy)]
pub enum TextStyle {
    Heading,
    Blue,
    Magenta,
    Green,
    Yellow,
    Error,
}

fn color_enabled(is_terminal: bool, no_color: bool, dumb_terminal: bool) -> bool {
    is_terminal && !no_color && !dumb_terminal
}

fn terminal_color_enabled(is_terminal: bool) -> bool {
    let no_color = env::var_os("NO_COLOR").is_some();
    let dumb_terminal = env::var_os("TERM") == Some("dumb".into());
    color_enabled(is_terminal, no_color, dumb_terminal)
}

pub fn stdout_color_enabled() -> bool {
    terminal_color_enabled(io::stdout().is_terminal())
}

/// Style text only at the terminal boundary; disabled styling preserves its bytes.
pub fn styled(text: &str, style: TextStyle, enabled: bool) -> String {
    if !enabled {
        return text.to_string();
    }
    let code = match style {
        TextStyle::Heading => "1;36",
        TextStyle::Blue => "34",
        TextStyle::Magenta => "35",
        TextStyle::Green => "32",
        TextStyle::Yellow => "33",
        TextStyle::Error => "1;31",
    };
    format!("\x1b[{}m{}\x1b[0m", code, text)
}

pub fn print_heading(text: &str) {
    println!(
        "{}",
        styled(text, TextStyle::Heading, stdout_color_enabled())
    );
}

pub fn print_status(text: &str) {
    println!("{}", styled(text, TextStyle::Green, stdout_color_enabled()));
}

pub fn stderr_color_enabled() -> bool {
    terminal_color_enabled(io::stderr().is_terminal())
}

pub fn print_warning(text: &str) {
    let enabled = stderr_color_enabled();
    eprintln!("{}", styled(text, TextStyle::Yellow, enabled));
}

pub fn print_error(text: &str) {
    let enabled = stderr_color_enabled();
    eprintln!("{}", styled(text, TextStyle::Error, enabled));
}

pub mod demo;

#[cfg(test)]
mod tests;
