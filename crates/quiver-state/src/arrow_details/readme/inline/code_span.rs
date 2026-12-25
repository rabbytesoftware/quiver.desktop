pub(super) const CODE: char = '`';

pub(super) fn run_of(
    text: &str,
    mark: char,
) -> usize {
    text.len() - text.trim_start_matches(mark).len()
}

pub(super) fn code_length(text: &str) -> Option<usize> {
    let marks = run_of(text, CODE);
    let mut at = marks;
    while let Some(found) = text[at..].find(CODE) {
        at += found;
        let run = run_of(&text[at..], CODE);
        at += run;
        if run == marks {
            return Some(at);
        }
    }
    None
}

pub(super) fn find_outside_code(
    text: &str,
    mark: char,
) -> Option<usize> {
    let mut at = 0;
    while let Some(found) = text[at..].find([CODE, mark]) {
        at += found;
        if text[at..].starts_with(mark) {
            return Some(at);
        }
        at += code_length(&text[at..])?;
    }
    None
}

pub(super) fn code_in(span: &str) -> &str {
    let marks = run_of(span, CODE);
    let written = &span[marks..span.len() - marks];
    let inside = written
        .strip_prefix(' ')
        .and_then(|text| text.strip_suffix(' '));
    let has_words = !written.trim_matches(' ').is_empty();
    inside.filter(|_| has_words).unwrap_or(written)
}
