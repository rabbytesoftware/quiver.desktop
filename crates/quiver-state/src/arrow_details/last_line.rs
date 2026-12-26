use std::str::Chars;

const ESCAPE: char = '\u{1b}';
const BELL: char = '\u{7}';
const CONTROL_SEQUENCE: char = '\u{9b}';

fn skip_sequence(rest: &mut Chars<'_>) {
    rest.find(|next| matches!(next, '@'..='~'));
}

fn skip_text(rest: &mut Chars<'_>) {
    let end = rest.find(|next| matches!(*next, BELL | ESCAPE));
    if end == Some(ESCAPE) {
        rest.next();
    }
}

fn skip_code(rest: &mut Chars<'_>) {
    match rest.next() {
        Some('[') => skip_sequence(rest),
        Some(']' | 'P' | 'X' | '^' | '_') => skip_text(rest),
        Some(' '..='/') => {
            rest.find(|next| matches!(next, '0'..='~'));
        }
        _ => {}
    }
}

fn without_codes(line: &str) -> String {
    let mut rest = line.chars();
    let mut plain = String::with_capacity(line.len());
    while let Some(next) = rest.next() {
        match next {
            ESCAPE => skip_code(&mut rest),
            CONTROL_SEQUENCE => skip_sequence(&mut rest),
            '\t' => plain.push(' '),
            '\r' => plain.push('\r'),
            other if other.is_control() => {}
            other => plain.push(other),
        }
    }
    plain
}

fn left_on(line: &str) -> Option<String> {
    let plain = without_codes(line);
    let written = plain.rsplit('\r').map(str::trim);
    written
        .filter(|text| !text.is_empty())
        .map(String::from)
        .next()
}

pub(super) fn last_line(output: &str) -> Option<String> {
    output.lines().rev().find_map(left_on)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_last_line_with_words_and_without_codes() {
        for (output, expected) in [
            (
                "Unpacking files\nNo space left on device\n",
                Some("No space left on device"),
            ),
            ("no line end", Some("no line end")),
            ("Windows\r\nlines\r\n", Some("lines")),
            ("first\n\n  \n\u{1b}[0m\n", Some("first")),
            (
                "\u{1b}[1;31mport 8080\u{1b}[0m is taken",
                Some("port 8080 is taken"),
            ),
            ("\u{1b}[38:2::255:0:0mred\u{9b}0m", Some("red")),
            ("\u{1b}]0;title\u{7}after a bell", Some("after a bell")),
            (
                "\u{1b}]8;;https://a.b\u{1b}\\a link\u{1b}]8;;\u{1b}\\",
                Some("a link"),
            ),
            ("\u{1b}(Bplain\u{1b}7", Some("plain")),
            ("\u{8}a\u{0}\tb\u{7}", Some("a b")),
            ("10%\r50%\r100%", Some("100%")),
            ("10%\rdisk full\r\u{1b}[K\n", Some("disk full")),
            ("", None),
            ("\n \n\t\r\n\u{1b}[2J", None),
        ] {
            assert_eq!(last_line(output).as_deref(), expected, "{output:?}");
        }
    }
}
