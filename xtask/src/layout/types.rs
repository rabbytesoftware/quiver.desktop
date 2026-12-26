use super::rust_code::rust_code;

const TESTS: &str = "#[cfg(test)]\n";
const MODULE: &str = "mod";
const KINDS: [&str; 4] = ["struct", "enum", "trait", "union"];
const BEFORE_A_KIND: [&str; 2] = ["unsafe", "auto"];
const PUBLIC: &str = "pub";

pub(super) fn types_in(source: &str) -> Vec<String> {
    let code = rust_code(source).code;
    let types = without_tests_below(&code).lines().filter_map(type_of);
    types.map(str::to_owned).collect()
}

fn without_tests_below(code: &str) -> &str {
    let mut marks = code.match_indices(TESTS);
    let below = marks.find(|(at, mark)| opens_a_module(&code[at + mark.len()..]));
    below.map_or(code, |(at, _)| &code[..at])
}

fn opens_a_module(code: &str) -> bool {
    let line = code.lines().next().unwrap_or_default();
    let is_a_module = after_visibility(line).split_whitespace().next() == Some(MODULE);
    is_a_module && line.ends_with('{')
}

fn type_of(line: &str) -> Option<&str> {
    let mut words = after_visibility(line.trim_start())
        .split_whitespace()
        .skip_while(|word| BEFORE_A_KIND.contains(word));
    words.next().filter(|word| KINDS.contains(word))?;
    let is_in_a_name = |letter: char| letter.is_alphanumeric() || letter == '_';
    let name = words.next()?.split(|letter| !is_in_a_name(letter)).next();
    name.filter(|name| !name.is_empty())
}

fn after_visibility(line: &str) -> &str {
    let Some(rest) = line.strip_prefix(PUBLIC) else {
        return line;
    };
    match rest.strip_prefix('(').and_then(|rest| rest.split_once(')')) {
        Some((_, rest)) => rest,
        None => rest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_type_counts_wherever_it_stands() {
        let source = "pub struct One<T>(T);\npub(in crate::a) enum Two {}\nunsafe trait Three {}\n\
                      fn a() {\n    struct Four;\n}\n";
        assert_eq!(types_in(source), ["One", "Two", "Three", "Four"]);
    }

    #[test]
    fn a_name_in_a_text_a_template_and_the_tests_do_not_count() {
        let source = "let a = \"\nstruct A;\";\npub struct $name;\ntype B = u8;\nstructure(c);\n\
                      #[cfg(test)]\nmod a_part;\n\
                      #[cfg(test)]\npub(crate) mod tests {\n    struct Host;\n}\n";
        assert!(types_in(source).is_empty());
    }
}
