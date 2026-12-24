use super::HIDDEN;

const SEPARATORS: [char; 2] = [':', '='];
const HEADERS: [&str; 2] = ["authorization", "cookie"];
const NAMES: [&str; 12] = [
    "token",
    "secret",
    "password",
    "passwd",
    "passphrase",
    "pwd",
    "apikey",
    "privatekey",
    "accesskey",
    "pairingcode",
    "bearer",
    "credential",
];
const SHORT_NAME: &str = "pass";
const LISTS: [char; 2] = ['[', '{'];
const WRAPPING: &str = "Some(";

pub(super) fn hide(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(SEPARATORS) {
        let (before, after) = rest.split_at(at + 1);
        let value = value_after(&before[..at], after);
        kept.push_str(before);
        kept.push_str(&after[..value.start]);
        if !value.is_empty() {
            kept.push_str(HIDDEN);
        }
        rest = &after[value.end..];
    }
    kept + rest
}

fn value_after(
    before: &str,
    after: &str,
) -> std::ops::Range<usize> {
    let name = name_at_the_end(before);
    let is_header = HEADERS.iter().any(|header| name.contains(header));
    if !is_header && !is_secret(&name) {
        return 0..0;
    }
    let value = after.trim_start_matches(' ');
    let value = value.strip_prefix(WRAPPING).unwrap_or(value);
    let start = after.len() - value.len();
    if value.starts_with(HIDDEN) {
        return start..start;
    }
    if value.starts_with(LISTS) {
        return start..after.len();
    }
    let escaping = &value[..value.len() - value.trim_start_matches('\\').len()];
    match value[escaping.len()..].chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let start = start + escaping.len() + quote.len_utf8();
            let closing = format!("{escaping}{quote}");
            start..start + quoted_length(&after[start..], &closing)
        }
        _ => start..start + bare_length(value, is_header),
    }
}

fn name_at_the_end(before: &str) -> String {
    before
        .trim_end_matches(['"', '\'', '\\', ' '])
        .rsplit(|letter: char| !letter.is_alphanumeric() && !matches!(letter, '_' | '-'))
        .next()
        .unwrap_or_default()
        .replace(['_', '-'], "")
        .to_ascii_lowercase()
}

fn is_secret(name: &str) -> bool {
    name.ends_with(SHORT_NAME) || NAMES.iter().any(|secret| name.contains(secret))
}

fn quoted_length(
    value: &str,
    closing: &str,
) -> usize {
    value
        .match_indices(closing)
        .map(|(at, _)| at)
        .find(|at| !value[..*at].ends_with('\\'))
        .unwrap_or(value.len())
}

fn bare_length(
    value: &str,
    is_header: bool,
) -> usize {
    let ends = |letter: char| match is_header {
        true => letter == '\n',
        false => letter.is_whitespace() || matches!(letter, ',' | ';' | '&' | ')' | '}' | '"'),
    };
    value.find(ends).unwrap_or(value.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_secret_name_is_set_to_is_hidden() {
        for (text, wanted) in [
            ("token=abc ns=x", "token=[hidden] ns=x"),
            ("JUPYTER_TOKEN=abc", "JUPYTER_TOKEN=[hidden]"),
            ("api-key: abc, port: 80", "api-key: [hidden], port: 80"),
            ("DB_PASS=abc;PORT=80", "DB_PASS=[hidden];PORT=80"),
            (
                r#"password="a b" port=80"#,
                r#"password="[hidden]" port=80"#,
            ),
            ("password='a b' port=80", "password='[hidden]' port=80"),
            (
                r#"{"n":1,"tokens":["a","b"]}"#,
                r#"{"n":1,"tokens":[hidden]"#,
            ),
            (r#"{"token":"a\"b","n":1}"#, r#"{"token":"[hidden]","n":1}"#),
            (
                r#"{"err":"{\"token\":\"a b\",\"n\":1}"}"#,
                r#"{"err":"{\"token\":\"[hidden]\",\"n\":1}"}"#,
            ),
            (r#"token: Some("abc")"#, r#"token: Some("[hidden]")"#),
            ("Cookie: a=b; c=d\nHost: x", "Cookie: [hidden]\nHost: x"),
            ("token=[hidden]", "token=[hidden]"),
            ("the token was refused: 401", "the token was refused: 401"),
            ("port: 80, name=game", "port: 80, name=game"),
            ("token=", "token="),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }
}
