use super::*;

fn passage(id: &str, filename: &str, first_page: i32, last_page: i32) -> Passage {
    Passage {
        id: id.into(),
        source_file: filename.into(),
        page_start: first_page,
        page_end: last_page,
        text: "Synthetic reference text, not learner testimony.".into(),
        similarity: 0.8,
    }
}

#[test]
fn numbered_citations_are_deduplicated_in_order_of_first_use() -> Result<()> {
    assert_eq!(
        citation_numbers("Compare [2], [1], then [2] and [3].")?,
        vec![2, 1, 3]
    );
    assert_eq!(citation_numbers("Unicode prose 风 [12].")?, vec![12]);
    Ok(())
}

#[test]
fn uncited_prose_needs_no_source_marker() -> Result<()> {
    let references = References::default();
    for answer in ["A conceptual explanation.", "[An ordinary aside]", ""] {
        assert!(citation_numbers(answer)?.is_empty());
        assert_eq!(references.footnotes(answer, &[])?, "");
    }
    Ok(())
}

#[test]
fn malformed_numeric_markers_zero_and_overflow_are_errors() {
    for answer in [
        "Unclosed [1",
        "Grouped [1, 2]",
        "Range [1-2]",
        "Suffix [1a]",
        "Whitespace [1 ]",
        "Leading whitespace [ 99]",
        "Negative [-1]",
        "Positive sign [+1]",
        "Unicode number [١]",
        "Link [1](https://example.invalid)",
        "Zero [0]",
        "Leading zero [01]",
        "Overflow [999999999999999999999999999999999999999999999999]",
    ] {
        assert!(citation_numbers(answer).is_err(), "accepted {answer}");
    }
}

#[test]
fn unknown_numbers_and_old_source_syntax_are_not_registered_evidence() {
    let mut references = References::default();
    references.register(&passage("synthetic-a", "fixture-a.pdf", 3, 3));
    assert!(references.footnotes("Unknown [2]", &[1]).is_err());
    assert!(references.footnotes("[source:synthetic-a]", &[1]).is_err());
}

#[test]
fn stable_numbers_keep_the_first_registered_source_location() -> Result<()> {
    let mut references = References::default();
    assert_eq!(
        references.register(&passage("synthetic-a", "fixture-a.pdf", 3, 3)),
        1
    );
    assert_eq!(
        references.register(&passage("synthetic-b", "fixture-b.pdf", 8, 10)),
        2
    );
    assert_eq!(
        references.register(&passage("synthetic-a", "changed-label.pdf", 40, 41)),
        1
    );
    assert_eq!(
        references.footnotes("Compare [2] with [1] and [2].", &[1, 2])?,
        "[2] fixture-b.pdf, PDF pages 8–10\n[1] fixture-a.pdf, PDF page 3"
    );
    Ok(())
}

#[test]
fn only_sources_outside_the_current_turn_are_labeled_earlier_turn() -> Result<()> {
    let mut references = References::default();
    references.register(&passage("synthetic-a", "fixture-a.pdf", 3, 3));
    references.register(&passage("synthetic-b", "fixture-b.pdf", 8, 10));
    assert_eq!(
        references.footnotes("Earlier [1], current [2].", &[2])?,
        "[1] fixture-a.pdf, PDF page 3 (earlier-turn source)\n[2] fixture-b.pdf, PDF pages 8–10"
    );
    assert_eq!(
        references.footnotes("Earlier [2]", &[])?,
        "[2] fixture-b.pdf, PDF pages 8–10 (earlier-turn source)"
    );
    Ok(())
}
