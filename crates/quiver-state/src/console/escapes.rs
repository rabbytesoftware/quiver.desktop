pub(super) const ESCAPE: char = '\u{1b}';

const BELL: char = '\u{7}';

pub(super) fn without_escapes(text: &str) -> String {
    let mut shown = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, escape)) = rest.split_once(ESCAPE) {
        shown.push_str(before);
        let Some(after) = after_escape(escape) else {
            shown.push(ESCAPE);
            shown.push_str(escape);
            return shown;
        };
        rest = after;
    }
    shown.push_str(rest);
    shown
}

fn after_escape(escape: &str) -> Option<&str> {
    let kind = escape.chars().next()?;
    let body = &escape[kind.len_utf8()..];
    match kind {
        '[' => after_the_last(body.trim_start_matches(is_parameter), '@'),
        ']' | 'P' | 'X' | '^' | '_' => after_string(body),
        _ => after_the_last(escape, '0'),
    }
}

fn after_the_last(
    escape: &str,
    lowest: char,
) -> Option<&str> {
    let last = escape.trim_start_matches(is_intermediate);
    if last.is_empty() {
        return None;
    }
    let ends_it = |letter: char| (lowest..='~').contains(&letter);
    Some(last.strip_prefix(ends_it).unwrap_or(last))
}

fn after_string(body: &str) -> Option<&str> {
    let end = body.find([BELL, ESCAPE])?;
    let (_, end) = body.split_at(end);
    if let Some(after) = end.strip_prefix(BELL) {
        return Some(after);
    }
    match end.strip_prefix(ESCAPE)? {
        "" => None,
        after => Some(after.strip_prefix('\\').unwrap_or(end)),
    }
}

fn is_parameter(letter: char) -> bool {
    ('0'..='?').contains(&letter)
}

fn is_intermediate(letter: char) -> bool {
    (' '..='/').contains(&letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_escape_leaves_only_what_is_read() {
        for escape in [
            "[0m",
            "[38:2:255:0:0m",
            "[?25l",
            "[>c",
            "[3~",
            "[2@",
            "[1 q",
            "(B",
            ")0",
            "7",
            "8",
            "=",
            "M",
            " F",
            "]0;a title\u{7}",
            "]8;;https://example.com\u{1b}\\",
            "P1$r0m\u{1b}\\",
            "_app\u{1b}\\",
        ] {
            let text = format!("a\u{1b}{escape}b");
            assert_eq!(without_escapes(&text), "ab", "{escape:?}");
        }
    }

    #[test]
    fn an_escape_that_has_not_ended_is_left_as_it_is() {
        for escape in ["", "[", "[12", "[1 ", "(", "]0;a title", "]0;a title\u{1b}"] {
            let text = format!("a\u{1b}[0mb\u{1b}{escape}");
            let wanted = format!("ab\u{1b}{escape}");
            assert_eq!(without_escapes(&text), wanted, "{escape:?}");
        }
    }

    #[test]
    fn what_can_not_belong_to_an_escape_is_read() {
        for (text, wanted) in [
            ("\u{1b}[12é", "é"),
            ("\u{1b}é", "é"),
            ("\u{1b}\u{1b}[0mb", "b"),
            ("\u{1b}]0;title\u{1b}[0mb", "b"),
        ] {
            assert_eq!(without_escapes(text), wanted, "{text:?}");
        }
    }
}
