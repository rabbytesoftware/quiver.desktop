pub(super) const CODE: char = '`';
pub(super) const ESCAPE: char = '\\';

pub(super) fn run_of(
    text: &str,
    mark: char,
) -> usize {
    text.chars().take_while(|letter| *letter == mark).count()
}

pub(super) fn end_of_code(
    text: &str,
    marks: usize,
) -> Option<usize> {
    let mut read = 0;
    while let Some(start) = text[read..].find(CODE) {
        let found = run_of(&text[read + start..], CODE);
        if found == marks {
            return Some(read + start);
        }
        read += start + found;
    }
    None
}

pub(super) fn after_what_stands_at(
    text: &str,
    at: usize,
) -> usize {
    let Some(letter) = text[at..].chars().next() else {
        return text.len();
    };
    match letter {
        CODE => after_the_code(text, at),
        ESCAPE => after_the_escaped(text, at),
        _ => at + letter.len_utf8(),
    }
}

fn after_the_code(
    text: &str,
    at: usize,
) -> usize {
    let marks = run_of(&text[at..], CODE);
    let end = end_of_code(&text[at + marks..], marks);
    at + marks + end.map_or(0, |end| end + marks)
}

fn after_the_escaped(
    text: &str,
    at: usize,
) -> usize {
    let next = at + ESCAPE.len_utf8();
    let escaped = text[next..].chars().next();
    next + escaped.map_or(0, char::len_utf8)
}

pub(super) fn closing_bracket(
    text: &str,
    [open, close]: [char; 2],
) -> Option<usize> {
    let (mut at, mut depth) = (0, 0_usize);
    while let Some(letter) = text[at..].chars().next() {
        if letter == close && depth == 0 {
            return Some(at);
        }
        depth = match letter {
            _ if letter == open => depth + 1,
            _ if letter == close => depth - 1,
            _ => depth,
        };
        at = after_what_stands_at(text, at);
    }
    None
}
