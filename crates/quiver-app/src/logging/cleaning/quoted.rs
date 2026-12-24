use std::ops::Range;

pub(super) fn is_a_quote(letter: char) -> bool {
    matches!(letter, '"' | '\'' | '\\')
}

pub(super) fn past_the_quotes(text: &str) -> &str {
    text.trim_start_matches(is_a_quote)
}

pub(super) fn inside(text: &str) -> Option<Range<usize>> {
    let quote = text.trim_start_matches('\\');
    let escaping = &text[..text.len() - quote.len()];
    let quote = quote
        .chars()
        .next()
        .filter(|sign| matches!(sign, '"' | '\''))?;
    let closing = format!("{escaping}{quote}");
    let value = &text[closing.len()..];
    let length = value
        .match_indices(&closing)
        .map(|(at, _)| at)
        .find(|at| !value[..*at].ends_with('\\'))
        .unwrap_or(value.len());
    Some(closing.len()..closing.len() + length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_stands_between_two_quotes_of_a_kind_is_found() {
        for (text, wanted) in [
            (r#""a b" c"#, Some("a b")),
            (r#""a\"b" c"#, Some(r#"a\"b"#)),
            (r#"\"a b\", c"#, Some("a b")),
            ("'a' b", Some("a")),
            (r#""a b"#, Some("a b")),
            ("a b", None),
        ] {
            assert_eq!(inside(text).map(|part| &text[part]), wanted);
        }
    }
}
