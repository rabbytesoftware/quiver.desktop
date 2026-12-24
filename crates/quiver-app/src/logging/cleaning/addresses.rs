use super::{words, HIDDEN};

const AFTER_SCHEME: &str = "://";
const QUERY_OR_FRAGMENT: [char; 2] = ['?', '#'];

pub(super) fn hide(text: &str) -> String {
    words::replace_each(text, |word| match word.split_once(AFTER_SCHEME) {
        Some((scheme, rest)) => format!("{scheme}{AFTER_SCHEME}{}", without_secrets(rest)),
        None => without_query(word),
    })
}

fn without_secrets(rest: &str) -> String {
    let (place, query) = halves(rest);
    match (place.rsplit_once('@'), query.contains('@')) {
        (Some((_, place)), _) => format!("{HIDDEN}@{place}{}", hidden_query(query)),
        (None, true) => HIDDEN.to_owned(),
        (None, false) => format!("{place}{}", hidden_query(query)),
    }
}

fn without_query(word: &str) -> String {
    let (path, query) = halves(word);
    if !path.contains('/') {
        return word.to_owned();
    }
    format!("{path}{}", hidden_query(query))
}

fn halves(address: &str) -> (&str, &str) {
    let end = address.find(QUERY_OR_FRAGMENT).unwrap_or(address.len());
    address.split_at(end)
}

fn hidden_query(query: &str) -> String {
    match query.chars().next() {
        Some(sign) => format!("{sign}{HIDDEN}"),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_keeps_its_place_and_loses_who_and_what_was_asked() {
        for (text, wanted) in [
            ("https://host/v0/health", "https://host/v0/health"),
            ("https://me:pw@host/x", "https://[hidden]@host/x"),
            ("https://token@host", "https://[hidden]@host"),
            ("https://me:p/w@host/x", "https://[hidden]@host/x"),
            ("https://me:p?w@host/x", "https://[hidden]"),
            ("https://me:p)w@host/x", "https://[hidden]@host/x"),
            ("wss://host/x?a=1&b=2", "wss://host/x?[hidden]"),
            ("wss://host?a=1", "wss://host?[hidden]"),
            ("https://host/x?mail=me@home", "https://[hidden]"),
            ("https://host/#access_token=abc", "https://host/#[hidden]"),
            (
                "(https://host/x?a=1): refused",
                "(https://host/x?[hidden]): refused",
            ),
            (
                "Some(\"https://u:p@host\")",
                "Some(\"https://[hidden]@host\")",
            ),
            (
                "unix:///home/me/.quiver/quiver.sock",
                "unix:///home/me/.quiver/quiver.sock",
            ),
            (
                "opening /v0/x?q=secret failed",
                "opening /v0/x?[hidden] failed",
            ),
            ("path=/v0/x?q=secret", "path=/v0/x?[hidden]"),
            ("github.com/me/game@stable", "github.com/me/game@stable"),
            ("issue #12, why? what?no", "issue #12, why? what?no"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }
}
