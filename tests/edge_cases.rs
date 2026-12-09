#[path = "../src/strip.rs"]
mod strip;

use strip::strip_ansi;

#[test]
fn empty_input_has_no_sequences() {
    let result = strip_ansi("");
    assert_eq!(result.text, "");
    assert_eq!(result.sequences, 0);
}

#[test]
fn only_escape_sequences_produce_empty_text() {
    let input = "\u{1b}[31m\u{1b}[0m";
    let result = strip_ansi(input);
    assert_eq!(result.text, "");
    assert_eq!(result.sequences, 2);
}

#[test]
fn newlines_are_preserved_inside_a_string() {
    let input = "one\n\u{1b}[32mtwo\u{1b}[0m";
    let result = strip_ansi(input);
    assert_eq!(result.text, "one\ntwo");
    assert_eq!(result.sequences, 2);
}
