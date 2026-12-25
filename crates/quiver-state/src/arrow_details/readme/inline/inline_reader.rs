use super::{InlinePiece, InlineStyle};

const CODE: char = '`';
const EMPHASIS: [char; 3] = ['*', '_', '~'];
const LONGEST_EMPHASIS: usize = 3;
const ADDRESSES: [&str; 2] = ["https://", "http://"];
const AFTER_AN_ADDRESS: [char; 9] = ['.', ',', ':', ';', '!', '?', ')', '*', '_'];

#[derive(Default)]
pub(super) struct InlineReader {
    pieces: Vec<InlinePiece>,
    before: Option<char>,
}

impl InlineReader {
    pub(super) fn finish(self) -> Vec<InlinePiece> {
        self.pieces
    }

    pub(super) fn read(
        &mut self,
        source: &str,
        style: &InlineStyle,
    ) -> Option<()> {
        let mut rest = source;
        while let Some(letter) = rest.chars().next() {
            let read = match letter {
                CODE => self.code(rest, style),
                '\\' => self.escaped(rest, style),
                '[' => self.link(rest, style)?,
                '<' if rest[1..].starts_with(|next: char| !next.is_whitespace()) => return None,
                '&' if is_an_entity(rest) => return None,
                '@' => return None,
                _ if EMPHASIS.contains(&letter) => self.emphasis(rest, letter, style)?,
                _ if ADDRESSES.iter().any(|start| rest.starts_with(start)) => {
                    self.address(rest, style)
                }
                _ => self.plain(&rest[..letter.len_utf8()], style),
            };
            rest = &rest[read..];
        }
        Some(())
    }

    fn plain(
        &mut self,
        text: &str,
        style: &InlineStyle,
    ) -> usize {
        self.before = text.chars().next_back().or(self.before);
        match self.pieces.last_mut().filter(|last| last.style == *style) {
            Some(last) => last.text.push_str(text),
            None => self.pieces.push(InlinePiece {
                text: text.to_owned(),
                style: style.clone(),
            }),
        }
        text.len()
    }

    fn escaped(
        &mut self,
        rest: &str,
        style: &InlineStyle,
    ) -> usize {
        let next = rest[1..].chars().next();
        match next.filter(char::is_ascii_punctuation) {
            Some(_) => 1 + self.plain(&rest[1..2], style),
            None => self.plain(&rest[..1], style),
        }
    }

    fn code(
        &mut self,
        rest: &str,
        style: &InlineStyle,
    ) -> usize {
        let marks = run_of(rest, CODE);
        let Some(end) = closing_run(&rest[marks..], CODE, marks) else {
            return self.plain(&rest[..marks], style);
        };
        let written = &rest[marks..marks + end];
        let inside = written
            .strip_prefix(' ')
            .and_then(|text| text.strip_suffix(' '));
        let code = inside
            .filter(|text| !text.trim().is_empty())
            .unwrap_or(written);
        let of_code = InlineStyle {
            is_code: true,
            ..style.clone()
        };
        self.plain(code, &of_code);
        2 * marks + end
    }

    fn emphasis(
        &mut self,
        rest: &str,
        mark: char,
        style: &InlineStyle,
    ) -> Option<usize> {
        let marks = run_of(rest, mark);
        let inside = &rest[marks..];
        let next = inside.chars().next();
        let is_inside_a_word = mark == '_' && self.before.is_some_and(char::is_alphanumeric);
        let opens = next.is_some_and(|next| !next.is_whitespace()) && !is_inside_a_word;
        if !opens {
            return Some(self.plain(&rest[..marks], style));
        }
        let Some(end) = closing_emphasis(inside, mark, marks) else {
            let may_close_otherwise = inside.contains(mark);
            return (!may_close_otherwise).then(|| self.plain(&rest[..marks], style));
        };
        self.read(&inside[..end], &emphasised(style, mark, marks)?)?;
        Some(2 * marks + end)
    }

    fn link(
        &mut self,
        rest: &str,
        style: &InlineStyle,
    ) -> Option<usize> {
        let Some(label_end) = closing_bracket(&rest[1..], '[', ']') else {
            return Some(self.plain(&rest[..1], style));
        };
        let after = &rest[label_end + 2..];
        let target = after.strip_prefix('(')?;
        let target_end = closing_bracket(target, '(', ')')?;
        let url = target[..target_end].trim();
        if url.is_empty() || url.contains([' ', '<', '\\', '&']) {
            return None;
        }
        let of_link = InlineStyle {
            link: Some(url.to_owned()),
            ..style.clone()
        };
        self.read(&rest[1..=label_end], &of_link)?;
        Some(label_end + target_end + 4)
    }

    fn address(
        &mut self,
        rest: &str,
        style: &InlineStyle,
    ) -> usize {
        let end =
            rest.find(|letter: char| letter.is_whitespace() || letter == '<' || letter == CODE);
        let address = rest[..end.unwrap_or(rest.len())].trim_end_matches(AFTER_AN_ADDRESS);
        let of_link = InlineStyle {
            link: style.link.clone().or_else(|| Some(address.to_owned())),
            ..style.clone()
        };
        self.plain(address, &of_link)
    }
}

fn run_of(
    text: &str,
    mark: char,
) -> usize {
    text.chars().take_while(|letter| *letter == mark).count()
}

fn closing_run(
    text: &str,
    mark: char,
    marks: usize,
) -> Option<usize> {
    let mut read = 0;
    while let Some(start) = text[read..].find(mark) {
        let found = run_of(&text[read + start..], mark);
        if found == marks {
            return Some(read + start);
        }
        read += start + found;
    }
    None
}

fn after_the_code(
    text: &str,
    at: usize,
) -> usize {
    let marks = run_of(&text[at..], CODE);
    let end = closing_run(&text[at + marks..], CODE, marks);
    at + marks + end.map_or(0, |end| end + marks)
}

fn closing_emphasis(
    text: &str,
    mark: char,
    marks: usize,
) -> Option<usize> {
    let mut at = 0;
    while let Some(letter) = text[at..].chars().next() {
        let found = run_of(&text[at..], mark);
        if found == marks && closes(text, at, marks, mark) {
            return Some(at);
        }
        at = match letter {
            CODE => after_the_code(text, at),
            '\\' => at + 1 + text[at + 1..].chars().next().map_or(0, char::len_utf8),
            _ => at + letter.len_utf8().max(found),
        };
    }
    None
}

fn closes(
    text: &str,
    at: usize,
    marks: usize,
    mark: char,
) -> bool {
    let before = text[..at].chars().next_back();
    let after = text[at + marks..].chars().next();
    let is_inside_a_word = mark == '_' && after.is_some_and(char::is_alphanumeric);
    before.is_some_and(|before| !before.is_whitespace()) && !is_inside_a_word
}

fn closing_bracket(
    text: &str,
    open: char,
    close: char,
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
        at = match letter {
            CODE => after_the_code(text, at),
            '\\' => at + 1 + text[at + 1..].chars().next().map_or(0, char::len_utf8),
            _ => at + letter.len_utf8(),
        };
    }
    None
}

fn emphasised(
    style: &InlineStyle,
    mark: char,
    marks: usize,
) -> Option<InlineStyle> {
    if marks > LONGEST_EMPHASIS {
        return None;
    }
    let style = style.clone();
    Some(match (mark, marks) {
        ('~', _) => InlineStyle {
            is_struck: true,
            ..style
        },
        (_, 1) => InlineStyle {
            is_italic: true,
            ..style
        },
        (_, 2) => InlineStyle {
            is_bold: true,
            ..style
        },
        _ => InlineStyle {
            is_bold: true,
            is_italic: true,
            ..style
        },
    })
}

fn is_an_entity(text: &str) -> bool {
    let name = text[1..].split_once(';').map(|(name, _)| name);
    let is_part = |letter: char| letter.is_ascii_alphanumeric() || letter == '#';
    name.is_some_and(|name| !name.is_empty() && name.chars().all(is_part))
}
