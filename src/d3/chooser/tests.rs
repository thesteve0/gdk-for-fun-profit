use super::*;
use std::io::Cursor;

#[test]
fn chooser_reprompts_and_requires_explicit_saved_learning_selection() -> io::Result<()> {
    assert_eq!(
        choose_conversation(&mut Cursor::new("\n3\nq\n 1 \r\n"))?,
        Some(ConversationChoice::Fresh)
    );
    assert_eq!(
        choose_conversation(&mut Cursor::new(" 2 \n"))?,
        Some(ConversationChoice::WithLearnings)
    );
    assert_eq!(choose_conversation(&mut Cursor::new(" /quit \n"))?, None);
    assert_eq!(choose_conversation(&mut Cursor::new(""))?, None);
    assert_eq!(
        choose_conversation(&mut Cursor::new("not a choice\n"))?,
        None
    );
    Ok(())
}

#[test]
fn line_input_distinguishes_blank_line_final_line_and_eof() -> io::Result<()> {
    let mut input = Cursor::new("\r\n  learner text  \r\nlast line");
    assert_eq!(read_line(&mut input, "")?, Some(String::new()));
    assert_eq!(
        read_line(&mut input, "")?,
        Some("  learner text  ".to_owned())
    );
    assert_eq!(read_line(&mut input, "")?, Some("last line".to_owned()));
    assert_eq!(read_line(&mut input, "")?, None);
    Ok(())
}
