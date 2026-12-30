use super::{words, HIDDEN};

const SCHEME: &str = "bearer";
const SHORTEST: usize = 8;
const KNOWN_STARTS: [&str; 8] = [
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "eyJ",
];

pub(super) fn hide(text: &str) -> String {
    words::replace_each(&after_bearer(text), |word| {
        match KNOWN_STARTS.iter().find_map(|start| word.find(start)) {
            Some(at) => format!("{}{HIDDEN}", &word[..at]),
            None => word.to_owned(),
        }
    })
}

fn after_bearer(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let mut kept = String::with_capacity(text.len());
    let mut from = 0;
    for (at, _) in lower.match_indices(SCHEME) {
        let after = &text[at + SCHEME.len()..];
        let token = after.trim_start();
        let length = token.find(ends_a_token).unwrap_or(token.len());
        if token.len() == after.len() || length < SHORTEST {
            continue;
        }
        let start = text.len() - token.len();
        kept.push_str(&text[from..start]);
        kept.push_str(HIDDEN);
        from = start + length;
    }
    kept + &text[from..]
}

fn ends_a_token(letter: char) -> bool {
    letter.is_whitespace() || matches!(letter, '"' | '\'' | '\\' | ',' | ')')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_without_a_name_is_hidden() {
        for (text, wanted) in [
            (
                "sent Bearer abcdefgh, refused",
                "sent Bearer [hidden], refused",
            ),
            ("Bearer\tabcdefgh", "Bearer\t[hidden]"),
            (
                "Bearer abcdefgh or Bearer ijklmnop",
                "Bearer [hidden] or Bearer [hidden]",
            ),
            ("a bearer token is needed", "a bearer token is needed"),
            ("cloned with ghp_abc123.", "cloned with [hidden]."),
            ("header=eyJhbGciOi.x.y", "header=[hidden]"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }
}
