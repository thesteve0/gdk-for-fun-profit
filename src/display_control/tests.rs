use super::*;

#[test]
fn terminal_colors_respect_redirection_no_color_and_dumb_terminals() {
    for terminal in [false, true] {
        for no_color in [false, true] {
            for dumb in [false, true] {
                assert_eq!(
                    color_enabled(terminal, no_color, dumb),
                    terminal && !no_color && !dumb
                );
            }
        }
    }
}

#[test]
fn styles_preserve_plain_text_and_reset_without_dimming() {
    let text = "label → payload\n$100.00";
    for (style, code) in [
        (TextStyle::Heading, "1;36"),
        (TextStyle::Blue, "34"),
        (TextStyle::Magenta, "35"),
        (TextStyle::Green, "32"),
        (TextStyle::Yellow, "33"),
        (TextStyle::Error, "1;31"),
    ] {
        assert_eq!(styled(text, style, false), text);
        let colored = styled(text, style, true);
        assert_eq!(colored, format!("\x1b[{}m{}\x1b[0m", code, text));
        assert!(!colored.contains("\x1b[2m"));
    }
}

#[test]
fn styling_decisions_support_distinct_stream_terminal_flags() {
    let stdout_terminal = true;
    let stderr_terminal = false;
    assert!(color_enabled(stdout_terminal, false, false));
    assert!(!color_enabled(stderr_terminal, false, false));
    assert!(!color_enabled(stderr_terminal, true, false));
    assert!(!color_enabled(stdout_terminal, true, false));
    assert!(!color_enabled(stdout_terminal, false, true));
}

#[test]
fn actual_environment_gating_is_checked_in_isolated_processes() -> std::io::Result<()> {
    use std::process::Command;

    const EXPECTED: &str = "DAY_TRADER_TUTOR_COLOR_TEST_EXPECTED";
    if let Some(expected) = env::var_os(EXPECTED) {
        assert_eq!(terminal_color_enabled(true), expected == "enabled");
        assert!(!terminal_color_enabled(false));
        // The parent captures both streams, so neither is a terminal here.
        assert!(!stdout_color_enabled());
        assert!(!stderr_color_enabled());
        return Ok(());
    }

    for (no_color, term, expected) in [
        (false, "xterm", "enabled"),
        (true, "xterm", "disabled"),
        (false, "dumb", "disabled"),
        (true, "dumb", "disabled"),
    ] {
        let mut command = Command::new(env::current_exe()?);
        command
            .args([
                "--exact",
                "display_control::tests::actual_environment_gating_is_checked_in_isolated_processes",
                "--nocapture",
            ])
            .env(EXPECTED, expected)
            .env("TERM", term)
            .env_remove("NO_COLOR");
        if no_color {
            command.env("NO_COLOR", "");
        }
        let child = command.output()?;
        assert!(
            child.status.success(),
            "isolated color test failed: {}{}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
    }
    Ok(())
}
