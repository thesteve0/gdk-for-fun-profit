use super::*;

#[test]
fn only_exact_commands_are_application_controls() {
    assert_eq!(reply_action(" /finish "), Reply::Finish);
    assert_eq!(reply_action("/quit"), Reply::Quit);
    assert_eq!(reply_action(" \t"), Reply::Empty);
    for text in [
        "Explain /finish to me",
        "/help",
        "/finish later",
        "  What is a stop?  ",
    ] {
        assert_eq!(reply_action(text), Reply::Message(text));
    }
}

#[test]
fn context_contains_contract_and_guidance_but_no_reference_material_or_welcome() -> Result<()> {
    let context = load_context()?;
    assert_eq!(
        context,
        [
            include_str!("../tutor-contract.md"),
            include_str!("../getting-started-guidance.md"),
        ]
        .join("\n\n")
    );
    assert!(!context.contains(WELCOME));
    assert!(!context.contains("# Getting started in day trading — educational material"));
    assert!(!context.contains("## Source attribution"));
    for boundary in [
        "educational day-trading learning partner",
        "Give no personalized recommendations",
        "Prices must be decimal strings",
        "never invent them or fabricate tool results",
        "Do not force a calculation for conceptual questions.",
        "fees, slippage, gaps, and execution uncertainty",
        "nor a guaranteed realized-loss ceiling",
        "Respond directly to the learner's message",
        "optional starting points, not required steps",
    ] {
        assert!(context.contains(boundary), "missing boundary: {boundary}");
    }
    for supplied_answer_or_inputs in ["$100.00", "$50.00", "$51.20", "200 shares"] {
        assert!(!context.contains(supplied_answer_or_inputs));
    }
    Ok(())
}

#[test]
fn prose_hides_common_markup_without_changing_values_or_arithmetic() {
    let original = "### Example\nThe **planned loss** is `$100.00`.\n*Orders* are not fills.\n2 * 3 * 4 = 24; 2*3*4 = 24; a*b*c.\n| entry | stop |\n#hashtag\n* a list item";
    let expected = "Example\nThe planned loss is $100.00.\nOrders are not fills.\n2 * 3 * 4 = 24; 2*3*4 = 24; a*b*c.\n| entry | stop |\n#hashtag\n* a list item";
    assert_eq!(render_prose(original), expected);
    assert!(original.contains("**planned loss**"));
    assert_eq!(
        render_prose("Unpaired `code and *asterisk"),
        "Unpaired `code and *asterisk"
    );
    assert_eq!(render_prose(""), "");
}
