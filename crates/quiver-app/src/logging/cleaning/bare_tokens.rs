use super::{words, HIDDEN};

const SCHEME: &str = "bearer ";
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
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.to_ascii_lowercase().find(SCHEME) {
        let (before, after) = rest.split_at(at + SCHEME.len());
        let end = after.find(ends_a_token).unwrap_or(after.len());
        kept.push_str(before);
        kept.push_str(match end < SHORTEST {
            true => &after[..end],
            false => HIDDEN,
        });
        rest = &after[end..];
    }
    kept + rest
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
            ("a bearer token is needed", "a bearer token is needed"),
            ("cloned with ghp_abc123.", "cloned with [hidden]."),
            ("header=eyJhbGciOi.x.y", "header=[hidden]"),
        ] {
            assert_eq!(hide(text), wanted);
        }
    }
}
