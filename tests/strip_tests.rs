#[path = "../src/strip.rs"]
mod strip;

use strip::strip_ansi;

#[test]
fn strips_color_sequences() {
    let input = "\u{1b}[31merror\u{1b}[0m";
    let result = strip_ansi(input);
    assert_eq!(result.text, "error");
    assert_eq!(result.sequences, 2);
}

#[test]
fn keeps_plain_text() {
    let result = strip_ansi("plain log line");
    assert_eq!(result.text, "plain log line");
    assert_eq!(result.sequences, 0);
}

#[test]
fn strips_osc_title_with_bel() {
    let input = "\u{1b}]0;build\u{7}done";
    let result = strip_ansi(input);
    assert_eq!(result.text, "done");
    assert_eq!(result.sequences, 1);
}

#[test]
fn strips_osc_title_with_string_terminator() {
    let input = "\u{1b}]0;build\u{1b}\\done";
    let result = strip_ansi(input);
    assert_eq!(result.text, "done");
    assert_eq!(result.sequences, 1);
}

#[test]
fn strips_two_byte_escape() {
    let input = "a\u{1b}cb";
    let result = strip_ansi(input);
    assert_eq!(result.text, "ab");
    assert_eq!(result.sequences, 1);
}

#[test]
fn removes_unterminated_csi() {
    let input = "start\u{1b}[32";
    let result = strip_ansi(input);
    assert_eq!(result.text, "start");
    assert_eq!(result.sequences, 1);
}

#[test]
fn strips_eight_bit_csi() {
    let input = "\u{9b}32mgreen\u{9b}0m";
    let result = strip_ansi(input);
    assert_eq!(result.text, "green");
    assert_eq!(result.sequences, 2);
}
