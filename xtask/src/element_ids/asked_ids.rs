use std::path::Path;

use super::{string_literals, IdPattern, TextConstants};

const ASKS: [&str; 12] = [
    ".click(",
    ".double_click(",
    ".enter_text(",
    ".find(",
    ".gone(",
    ".hover(",
    ".node(",
    ".right_click(",
    ".scroll(",
    ".type_into(",
    ".wait_node(",
    ".with_prefix(",
];
const FILTERS: [&str; 2] = ["\"id\":", "\"prefix\":"];
const FORMAT: &str = "format!(";

pub fn asked_ids(
    path: &Path,
    source: &str,
    constants: &TextConstants,
) -> Vec<String> {
    let asks = ASKS.iter().chain(&FILTERS);
    let places = asks.flat_map(|ask| {
        let found = source.match_indices(ask);
        found.map(|(at, ask)| at + ask.len())
    });
    places
        .filter_map(|at| text_of(first_value(&source[at..]), &source[..at], constants))
        .flat_map(|text| constants.written_out(path, &text))
        .filter(|id| IdPattern::of(id).names_something())
        .collect()
}

fn text_of(
    value: &str,
    before: &str,
    constants: &TextConstants,
) -> Option<String> {
    let value = value.trim().trim_start_matches('&');
    if value.starts_with('"') || value.starts_with(FORMAT) {
        return first_text(value);
    }
    if !is_a_name(value) {
        return None;
    }
    if constants.has(value) {
        return Some(format!("{{{value}}}"));
    }
    text_of_variable(value, before)
}

fn first_text(value: &str) -> Option<String> {
    let first = string_literals(value).into_iter().next()?;
    Some(first.text)
}

fn is_a_name(value: &str) -> bool {
    let is_part = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    !value.is_empty() && value.chars().all(is_part)
}

fn text_of_variable(
    name: &str,
    before: &str,
) -> Option<String> {
    let function = before.rfind("fn ").map_or(before, |at| &before[at..]);
    let (_, value) = function.rsplit_once(&format!("let {name} = "))?;
    let value = value.trim_start().trim_start_matches('&');
    let is_text = value.starts_with('"') || value.starts_with(FORMAT);
    is_text.then(|| first_text(value)).flatten()
}

fn first_value(source: &str) -> &str {
    let mut depth = 0_usize;
    let mut is_text = false;
    let mut is_escaped = false;
    for (at, letter) in source.char_indices() {
        let ends = !is_text && depth == 0 && matches!(letter, ',' | ')' | '}' | ']');
        if ends {
            return &source[..at];
        }
        match letter {
            _ if is_escaped => is_escaped = false,
            '\\' => is_escaped = true,
            '"' => is_text = !is_text,
            '(' | '[' | '{' if !is_text => depth += 1,
            ')' | ']' | '}' if !is_text => depth -= 1,
            _ => {}
        }
    }
    source
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::RustFiles;
    use super::*;

    fn asked(source: &str) -> Vec<String> {
        let path = PathBuf::from("scenario.rs");
        let files = RustFiles {
            files: vec![(path.clone(), source.to_owned())],
        };
        asked_ids(&path, source, &TextConstants::of(&files))
    }

    #[test]
    fn whatever_is_asked_for_is_read_out_of_the_call() {
        for (source, wanted) in [
            (
                r#"app.click("arrow-app.stop").await"#,
                vec!["arrow-app.stop"],
            ),
            (r#"app.gone("consent").await"#, vec!["consent"]),
            (r#"app.node(&format!("a.{ns}.b", 1))"#, vec!["a.{ns}.b"]),
            (r#"app.scroll("a.b", 0.0, f(1))"#, vec!["a.b"]),
            (r#"json!({"id": "a.b", "present": true})"#, vec!["a.b"]),
            (r#"json!({"prefix": format!("a.{x}.")})"#, vec!["a.{x}."]),
            (r#"const PAGE: &str = "a.b"; app.node(PAGE)"#, vec!["a.b"]),
            (
                r#"fn one() { let row = format!("a.{ns}"); app.click(&row) }"#,
                vec!["a.{ns}"],
            ),
        ] {
            assert_eq!(asked(source), wanted, "{source}");
        }
    }

    #[test]
    fn what_is_put_together_at_run_time_is_not_guessed() {
        for source in [
            "nodes.find(|node| node.enabled)",
            "app.click(id)",
            "app.click(&row.id)",
            r#"fn one() { let id = "a.b"; } fn two(id: &str) { app.click(id) }"#,
            r#"app.click(&format!("{id}"))"#,
        ] {
            assert_eq!(asked(source), Vec::<String>::new(), "{source}");
        }
    }
}
