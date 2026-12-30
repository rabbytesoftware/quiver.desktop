use super::named_secrets::is_of_a_word;
use super::quoted;

pub(super) fn end_of_the_value(value: &str) -> usize {
    value
        .char_indices()
        .find(|(at, letter)| ends_a_value(*letter, &value[at + letter.len_utf8()..]))
        .map_or(value.len(), |(at, _)| at)
}

fn ends_a_value(
    letter: char,
    after: &str,
) -> bool {
    match letter {
        '"' | '\n' => true,
        ',' => begins(after.trim_start()),
        ';' | '&' => is_set(after.trim_start()),
        letter if letter.is_whitespace() => is_set(after.trim_start()),
        _ => false,
    }
}

pub(super) fn begins(text: &str) -> bool {
    let name = quoted::past_the_quotes(text);
    let after = name.trim_start_matches(is_of_a_word);
    if after.len() == name.len() {
        return false;
    }
    let is_quoted = name.len() < text.len();
    match is_quoted {
        true => quoted::past_the_quotes(after).starts_with(':'),
        false => after.starts_with(": ") || is_set(text),
    }
}

fn is_set(text: &str) -> bool {
    let after = text.trim_start_matches(is_of_a_word);
    let value = after.strip_prefix('=').unwrap_or_default();
    after.len() < text.len() && !value.is_empty() && !value.starts_with('=')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_ends_where_another_name_is_set() {
        for (text, value) in [
            ("a b c", "a b c"),
            ("a n=1", "a"),
            ("a;b", "a;b"),
            ("a;n=1", "a"),
            ("a&n=1", "a"),
            ("a, n: 1", "a"),
            ("a, b", "a, b"),
            (r#"1,"n":2"#, "1"),
            ("a b==", "a b=="),
            ("a\nb", "a"),
        ] {
            assert_eq!(&text[..end_of_the_value(text)], value);
        }
    }
}
