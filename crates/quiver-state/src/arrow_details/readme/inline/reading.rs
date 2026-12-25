use super::delimiter_run::DelimiterRun;
use super::links::{address, link, starts_an_address};
use super::skipping::{closing_bracket, end_of_code, run_of, CODE, ESCAPE};
use super::{InlinePiece, InlineRead, InlineStyle};

const STRUCK: char = '~';
const EMPHASIS: [char; 3] = ['*', '_', STRUCK];
const MOST_STRUCK: usize = 2;
const MOST_EMPHASIS: usize = 3;

pub(super) fn has_mixed_marks(source: &str) -> bool {
    let is_mark = |letter: char| EMPHASIS.contains(&letter);
    let pairs = source.chars().zip(source.chars().skip(1));
    let mixed = pairs
        .clone()
        .any(|(first, second)| is_mark(first) && is_mark(second) && first != second);
    let escaped = pairs
        .zip(source.chars().skip(2))
        .any(|((first, second), third)| first == ESCAPE && is_mark(second) && is_mark(third));
    mixed || escaped
}

pub(super) fn read(
    source: &str,
    style: &InlineStyle,
) -> Option<Vec<InlinePiece>> {
    let mut pieces: Vec<InlinePiece> = Vec::new();
    let mut at = 0;
    while at < source.len() {
        let found = read_at(source, at, style)?;
        at += found.length;
        add(&mut pieces, found.pieces);
    }
    Some(pieces)
}

fn add(
    pieces: &mut Vec<InlinePiece>,
    found: Vec<InlinePiece>,
) {
    for piece in found {
        match pieces.last_mut().filter(|last| last.style == piece.style) {
            Some(last) => last.text.push_str(&piece.text),
            None => pieces.push(piece),
        }
    }
}

fn read_at(
    source: &str,
    at: usize,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let rest = &source[at..];
    let letter = rest.chars().next()?;
    match letter {
        CODE => Some(code(rest, style)),
        ESCAPE => Some(escaped(rest, style)),
        '[' => link(rest, style),
        '@' => None,
        '<' if rest[1..].starts_with(|next: char| !next.is_whitespace()) => None,
        '&' if is_an_entity(rest) => None,
        _ if EMPHASIS.contains(&letter) => emphasis(source, at, letter, style),
        _ if starts_an_address(rest) => address(rest, source[..at].chars().next_back(), style),
        _ => Some(InlineRead::plain(&rest[..letter.len_utf8()], style)),
    }
}

fn escaped(
    rest: &str,
    style: &InlineStyle,
) -> InlineRead {
    let after = &rest[ESCAPE.len_utf8()..];
    let next = after.chars().next().filter(char::is_ascii_punctuation);
    match next {
        Some(mark) => {
            let length = ESCAPE.len_utf8() + mark.len_utf8();
            InlineRead::of(&rest[ESCAPE.len_utf8()..length], style, length)
        }
        None => InlineRead::plain(&rest[..ESCAPE.len_utf8()], style),
    }
}

fn code(
    rest: &str,
    style: &InlineStyle,
) -> InlineRead {
    let marks = run_of(rest, CODE);
    let Some(end) = end_of_code(&rest[marks..], marks) else {
        return InlineRead::plain(&rest[..marks], style);
    };
    let written = &rest[marks..marks + end];
    let inside = written
        .strip_prefix(' ')
        .and_then(|text| text.strip_suffix(' '))
        .filter(|_| !written.trim_matches(' ').is_empty());
    let of_code = InlineStyle {
        is_code: true,
        ..style.clone()
    };
    InlineRead::of(inside.unwrap_or(written), &of_code, marks + end + marks)
}

fn emphasis(
    source: &str,
    at: usize,
    mark: char,
    style: &InlineStyle,
) -> Option<InlineRead> {
    let run = DelimiterRun::at(source, at, mark);
    let start = at + run.marks;
    let literal = || Some(InlineRead::plain(&source[at..start], style));
    if mark == STRUCK && run.marks > MOST_STRUCK {
        return literal();
    }
    let later = DelimiterRun::all_after(source, start, mark);
    if !run.opens || later.iter().all(|later| !later.closes) {
        return literal();
    }
    let closing = later.iter().find(|later| later.marks == run.marks)?;
    let between: Vec<_> = later
        .iter()
        .take_while(|later| later.at < closing.at)
        .collect();
    let is_plain = closing.closes && !closing.opens && run.marks <= MOST_EMPHASIS;
    let is_paired = between.len().is_multiple_of(2);
    let has_a_triple = between.iter().any(|other| other.marks >= MOST_EMPHASIS);
    let is_nested = is_paired && !has_a_triple && (run.marks < MOST_EMPHASIS || between.is_empty());
    let inside = &source[start..closing.at];
    if !is_plain || !is_nested || has_loose_brackets(inside) {
        return None;
    }
    Some(InlineRead {
        pieces: read(inside, &emphasised(style, mark, run.marks))?,
        length: closing.at + closing.marks - at,
    })
}

fn has_loose_brackets(text: &str) -> bool {
    let opened = text.find('[');
    let is_loose = |start: usize| closing_bracket(&text[start + 1..], ['[', ']']).is_none();
    opened.is_some_and(is_loose) || (opened.is_none() && text.contains(']'))
}

fn emphasised(
    style: &InlineStyle,
    mark: char,
    marks: usize,
) -> InlineStyle {
    let style = style.clone();
    if mark == STRUCK {
        return InlineStyle {
            is_struck: true,
            ..style
        };
    }
    InlineStyle {
        is_bold: style.is_bold || marks > 1,
        is_italic: style.is_italic || marks != 2,
        ..style
    }
}

fn is_an_entity(text: &str) -> bool {
    let name = text[1..].split_once(';').map(|(name, _)| name);
    let is_part = |letter: char| letter.is_ascii_alphanumeric() || letter == '#';
    name.is_some_and(|name| !name.is_empty() && name.chars().all(is_part))
}
