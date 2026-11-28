//! Small numbered references: membership identifies a supplied source, not support for a claim.

use anyhow::{ensure, Context, Result};

use super::Passage;

#[derive(Default)]
pub struct References(Vec<Source>);

// Retain only labels from earlier turns, not their passage text.
struct Source {
    id: String,
    filename: String,
    first_page: i32,
    last_page: i32,
}

impl References {
    /// The same stored chunk keeps its number throughout this selection.
    pub fn register(&mut self, passage: &Passage) -> usize {
        if let Some(index) = self.0.iter().position(|source| source.id == passage.id) {
            return index + 1;
        }
        self.0.push(Source {
            id: passage.id.clone(),
            filename: passage.source_file.clone(),
            first_page: passage.page_start,
            last_page: passage.page_end,
        });
        self.0.len()
    }

    /// Call before displaying the answer. Unknown or malformed references are ordinary errors.
    pub fn footnotes(&self, answer: &str, current: &[usize]) -> Result<String> {
        let mut lines = Vec::new();
        for number in citation_numbers(answer)? {
            let source = self
                .0
                .get(number - 1)
                .with_context(|| format!("unknown reference [{number}]"))?;
            let pages = if source.first_page == source.last_page {
                format!("PDF page {}", source.first_page)
            } else {
                format!("PDF pages {}–{}", source.first_page, source.last_page)
            };
            let earlier = if current.contains(&number) {
                ""
            } else {
                " (earlier-turn source)"
            };
            lines.push(format!("[{number}] {}, {pages}{earlier}", source.filename));
        }
        Ok(lines.join("\n"))
    }
}

/// The demo's citation syntax is [1], [2], …, not grouped markers or Markdown links.
fn citation_numbers(answer: &str) -> Result<Vec<usize>> {
    let mut numbers = Vec::new();
    for (offset, _) in answer.match_indices('[') {
        let tail = &answer[offset + 1..];
        // Ordinary bracketed prose is not a citation. Old source-ID syntax is not supported.
        ensure!(
            !tail.starts_with("source:"),
            "use numbered references such as [1]"
        );
        let candidate = tail.trim_start().trim_start_matches(['+', '-']);
        if !candidate.starts_with(char::is_numeric) {
            continue;
        }
        let (digits, after) = tail
            .split_once(']')
            .context("unclosed numbered reference")?;
        ensure!(
            digits.bytes().all(|ch| ch.is_ascii_digit()),
            "malformed numbered reference"
        );
        ensure!(
            !after.starts_with('('),
            "use [1], not a numbered Markdown link"
        );
        let number: usize = digits.parse().context("invalid reference number")?;
        ensure!(
            number > 0 && digits == number.to_string(),
            "malformed reference number"
        );
        if !numbers.contains(&number) {
            numbers.push(number);
        }
    }
    Ok(numbers)
}

#[cfg(test)]
mod tests;
