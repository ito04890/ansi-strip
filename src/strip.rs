//! ANSI escape sequence stripping for log text.

/// Text after escape sequences have been removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripResult {
    /// Cleaned text.
    pub text: String,
    /// Number of escape sequences removed.
    pub sequences: usize,
}

/// Remove ANSI escape sequences from `input`.
///
/// Handles CSI (`ESC [ ... final`), OSC (`ESC ] ... BEL` or string
/// terminator), eight-bit CSI (`0x9b`), and simple two-byte escapes. An
/// unterminated sequence is removed through the end of the input.
pub fn strip_ansi(input: &str) -> StripResult {
    let mut text = String::with_capacity(input.len());
    let mut sequences = 0;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\u{1b}' => {
                sequences += 1;
                consume_escape(&mut chars);
            }
            '\u{9b}' => {
                sequences += 1;
                consume_csi(&mut chars);
            }
            _ => text.push(ch),
        }
    }

    StripResult { text, sequences }
}

fn consume_escape<I>(chars: &mut std::iter::Peekable<I>)
where
    I: Iterator<Item = char>,
{
    match chars.peek().copied() {
        Some('[') => {
            chars.next();
            consume_csi(chars);
        }
        Some(']') => {
            chars.next();
            consume_osc(chars);
        }
        Some(_) => {
            chars.next();
        }
        None => {}
    }
}

fn consume_csi<I>(chars: &mut std::iter::Peekable<I>)
where
    I: Iterator<Item = char>,
{
    for ch in chars.by_ref() {
        if ('@'..='~').contains(&ch) {
            break;
        }
    }
}

fn consume_osc<I>(chars: &mut std::iter::Peekable<I>)
where
    I: Iterator<Item = char>,
{
    while let Some(ch) = chars.next() {
        if ch == '\u{7}' {
            break;
        }
        if ch == '\u{1b}' && chars.peek() == Some(&'\\') {
            chars.next();
            break;
        }
    }
}
