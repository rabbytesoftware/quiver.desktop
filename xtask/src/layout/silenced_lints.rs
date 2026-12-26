use super::rust_code::rust_code;

const ATTRIBUTES: [&str; 2] = ["#[", "#!["];
const SILENCERS: [&str; 2] = ["allow", "expect"];

pub(super) fn lines_that_silence_a_lint(source: &str) -> Vec<usize> {
    let code = rust_code(source).code;
    let begin = code
        .match_indices('#')
        .map(|(at, _)| at)
        .filter(|at| ATTRIBUTES.iter().any(|open| code[*at..].starts_with(open)));
    begin
        .filter(|at| silences(attribute(&code[*at..])))
        .map(|at| code[..at].matches('\n').count() + 1)
        .collect()
}

fn attribute(code: &str) -> &str {
    let mut open = 0;
    for (at, letter) in code.char_indices() {
        match letter {
            '[' => open += 1,
            ']' if open == 1 => return &code[..at],
            ']' => open -= 1,
            _ => {}
        }
    }
    code
}

fn silences(attribute: &str) -> bool {
    let words = attribute.split('(').rev().skip(1);
    let mut names = words.map(|before| {
        let is_in_a_name = |letter: char| letter.is_alphanumeric() || letter == '_';
        before
            .trim_end()
            .rsplit(|letter| !is_in_a_name(letter))
            .next()
    });
    names.any(|name| name.is_some_and(|name| SILENCERS.contains(&name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_attribute_that_silences_is_found_in_every_form() {
        for (source, lines) in [
            ("#[allow(dead_code)]\nfn a() {}", vec![1]),
            ("fn a() {}\n#![expect(unused)]", vec![2]),
            ("#[cfg_attr(test, allow(unused))]", vec![1]),
            (
                "#[cfg_attr(\n    all(test),\n    expect(unused),\n)]",
                vec![1],
            ),
            ("#[should_panic(expected = \"allow(\")]", vec![]),
            (
                "#[tokio::test]\nfn a() { b.expect(\"c\"); allow(1) }",
                vec![],
            ),
            ("let a = \"#[allow(b)]\";", vec![]),
        ] {
            assert_eq!(lines_that_silence_a_lint(source), lines, "{source}");
        }
    }
}
