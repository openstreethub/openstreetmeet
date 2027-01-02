use osm_domain::{ShortText, ShortTextError};

#[test]
fn cleans_up_spaces_and_line_breaks() {
    let text = ShortText::new("  Open\n de\t Lyon ").unwrap();
    assert_eq!(text.as_str(), "Open de Lyon");
}

#[test]
fn refuses_a_blank_text() {
    for blank in ["", "  ", "\n"] {
        assert_eq!(ShortText::new(blank), Err(ShortTextError::Blank));
    }
}

#[test]
fn refuses_a_text_over_100_characters() {
    assert!(ShortText::new(&"é".repeat(100)).is_ok());
    assert_eq!(
        ShortText::new(&"é".repeat(101)),
        Err(ShortTextError::TooLong)
    );
}
