//! `/learned` is the only command that authorizes persistence.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Continue,
    Done,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Learned<'a> {
    pub mode: Mode,
    pub concept: &'a str,
}

impl<'a> Learned<'a> {
    pub(crate) fn parse(input: &'a str) -> Option<Self> {
        let (command, rest) = split_word(input.trim());
        if command != "/learned" {
            return None;
        }
        let (mode, concept) = split_word(rest);
        Some(match mode {
            "continue" => Self {
                mode: Mode::Continue,
                concept,
            },
            "done" => Self {
                mode: Mode::Done,
                concept,
            },
            _ => Self {
                mode: Mode::Continue,
                concept: rest,
            },
        })
    }
}

fn split_word(text: &str) -> (&str, &str) {
    text.split_once(char::is_whitespace)
        .map(|(word, rest)| (word, rest.trim()))
        .unwrap_or((text, ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_concept_and_default_continue() {
        for (input, mode, concept) in [
            ("/learned", Mode::Continue, ""),
            (" /learned stop orders ", Mode::Continue, "stop orders"),
            ("/learned continue", Mode::Continue, ""),
            (
                "/learned continue stop orders",
                Mode::Continue,
                "stop orders",
            ),
            ("/learned done", Mode::Done, ""),
            ("/learned done stop orders", Mode::Done, "stop orders"),
        ] {
            assert_eq!(Learned::parse(input), Some(Learned { mode, concept }));
        }
        for text in ["/learnedness", "Discuss /learned", "/finish", ""] {
            assert_eq!(Learned::parse(text), None);
        }
    }
}
