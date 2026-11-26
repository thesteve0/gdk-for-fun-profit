use super::*;
use std::io::Cursor;

#[test]
fn chooser_reprompts_until_selection_quit_or_eof() -> io::Result<()> {
    assert!(choose_lesson(&mut Cursor::new("\n2\nq\n 1 \r\n"))?);
    assert!(!choose_lesson(&mut Cursor::new(" /quit \n"))?);
    assert!(!choose_lesson(&mut Cursor::new(""))?);
    assert!(!choose_lesson(&mut Cursor::new("not a choice\n"))?);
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
