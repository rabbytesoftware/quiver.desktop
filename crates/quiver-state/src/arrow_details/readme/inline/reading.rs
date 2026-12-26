use super::code_span::{code_in, code_length, find_outside_code, run_of, CODE};
use super::{InlinePiece, InlineRead, InlineStyle};

const EMPHASIS: char = '*';
const ITALIC: usize = 1;
const BOLD: usize = 2;
const LABEL: [char; 2] = ['[', ']'];
const TARGET: [char; 2] = ['(', ')'];
const NOT_IN_A_TARGET: [char; 9] = [' ', '<', '"', '\'', '&', '\\', '(', '[', CODE];
const NOT_IN_WORDS: [char; 6] = ['_', '~', '\\', '<', '&', '@'];
const IN_AN_ADDRESS: [&str; 2] = ["://", "www."];

pub(super) fn read(
    text: &str,
    style: &InlineStyle,
) -> Option<Vec<InlinePiece>> {
    let mut pieces = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let found = read_at(text, at, style)?;
        at += found.length;
        pieces.extend(found.pieces);
    }
    Some(pieces)
}

fn read_at(
    text: &str,
    at: usize,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let rest = &text[at..];
    match rest.chars().next()? {
        CODE => code(rest, style),
        EMPHASIS => emphasis(text, at, style),
        first if first == LABEL[0] => link(rest, style),
        _ => words(rest, style),
    }
}

fn piece(
    text: &str,
    style: InlineStyle,
) -> Vec<InlinePiece> {
    let text = text.to_owned();
    vec![InlinePiece { text, style }]
}

fn words(
    rest: &str,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let length = rest.find([CODE, EMPHASIS, LABEL[0]]).unwrap_or(rest.len());
    let words = &rest[..length];
    let lowered = words.to_ascii_lowercase();
    let has_an_address = IN_AN_ADDRESS.iter().any(|part| lowered.contains(part));
    if has_an_address || words.contains(NOT_IN_WORDS) {
        return None;
    }
    let pieces = piece(words, style.clone());
    Some(InlineRead { pieces, length })
}

fn code(
    rest: &str,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let length = code_length(rest)?;
    let of_code = InlineStyle {
        is_code: true,
        ..style.clone()
    };
    let pieces = piece(code_in(&rest[..length]), of_code);
    Some(InlineRead { pieces, length })
}

fn is_beside_words(beside: Option<char>) -> bool {
    beside.is_none_or(|letter| letter.is_whitespace() || letter.is_ascii_punctuation())
}

fn is_ink(beside: Option<char>) -> bool {
    beside.is_some_and(|letter| !letter.is_whitespace())
}

fn emphasis(
    text: &str,
    at: usize,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let marks = run_of(&text[at..], EMPHASIS);
    if marks > BOLD || *style != InlineStyle::default() {
        return None;
    }
    let after = &text[at + marks..];
    let (inside, end) = after.split_at(find_outside_code(after, EMPHASIS)?);
    let beyond = &end[run_of(end, EMPHASIS)..];
    let opens = is_beside_words(text[..at].chars().next_back()) && is_ink(inside.chars().next());
    let closes = is_ink(inside.chars().next_back()) && is_beside_words(beyond.chars().next());
    if !opens || !closes || run_of(end, EMPHASIS) != marks {
        return None;
    }
    let emphasised = InlineStyle {
        is_bold: marks == BOLD,
        is_italic: marks == ITALIC,
        ..style.clone()
    };
    Some(InlineRead {
        pieces: read(inside, &emphasised)?,
        length: marks + inside.len() + marks,
    })
}

fn link(
    rest: &str,
    style: &InlineStyle,
) -> Option<InlineRead> {
    if style.link.is_some() {
        return None;
    }
    let label = rest.strip_prefix(LABEL[0])?;
    let (label, after) = label.split_at(find_outside_code(label, LABEL[1])?);
    let target = after.strip_prefix(LABEL[1])?.strip_prefix(TARGET[0])?;
    let (url, beyond) = target.split_once(TARGET[1])?;
    if url.is_empty() || url.contains(NOT_IN_A_TARGET) {
        return None;
    }
    let of_link = InlineStyle {
        link: Some(url.to_owned()),
        ..style.clone()
    };
    Some(InlineRead {
        pieces: read(label, &of_link)?,
        length: rest.len() - beyond.len(),
    })
}
