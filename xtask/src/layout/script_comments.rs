use super::script_syntax::ScriptSyntax;

const QUOTES: [char; 2] = ['"', '\''];
const HERE_TEXT: &str = "<<";
const HERE_STRING: &str = "<<<";
const READ_BY_A_PROGRAM: [&str; 5] = ["#!", "# shellcheck ", "# syntax=", "# escape=", "# noqa"];

pub(super) fn script_comments(
    source: &str,
    syntax: &ScriptSyntax,
) -> Vec<usize> {
    let mut lines = Vec::new();
    let mut end_of_text = None;
    for (at, line) in source.lines().enumerate() {
        if let Some(end) = end_of_text {
            end_of_text = (line.trim() != end).then_some(end);
            continue;
        }
        end_of_text = here_text(line);
        if has_comment(line, syntax) {
            lines.push(at + 1);
        }
    }
    lines
}

fn here_text(line: &str) -> Option<&str> {
    if line.contains(HERE_STRING) {
        return None;
    }
    let (_, after) = line.split_once(HERE_TEXT)?;
    let word = after.trim_start_matches(['-', ' ', '"', '\'']);
    let end = word
        .find(|letter: char| !letter.is_ascii_uppercase())
        .unwrap_or(word.len());
    (end > 0).then(|| &word[..end])
}

fn has_comment(
    line: &str,
    syntax: &ScriptSyntax,
) -> bool {
    let begins_a_block = |open| line.trim_start().starts_with(open);
    if syntax.opens_a_block.is_some_and(begins_a_block) {
        return true;
    }
    let Some(comment) = comment_in(line, syntax.marks) else {
        return false;
    };
    let mut directives = READ_BY_A_PROGRAM.iter();
    !directives.any(|directive| comment.starts_with(directive))
}

fn comment_in<'a>(
    line: &'a str,
    marks: &[char],
) -> Option<&'a str> {
    let mut quote = None;
    let mut before = ' ';
    for (at, letter) in line.char_indices() {
        match quote {
            Some(open) if open == letter && before != '\\' => quote = None,
            Some(_) => {}
            None if QUOTES.contains(&letter) => quote = Some(letter),
            None if marks.contains(&letter) && before.is_whitespace() => return Some(&line[at..]),
            None => {}
        }
        before = letter;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_stands_at_the_start_of_a_word() {
        for (line, wanted) in [
            ("# why", true),
            ("\tmake it # why", true),
            ("a=\"${b#c}\"; d=$#", false),
            ("printf '# a title'", false),
            ("MARK=\"it's # here\"", false),
            ("#!/usr/bin/env bash", false),
            ("# shellcheck disable=SC3043", false),
            ("import x  # noqa: E402", false),
        ] {
            let found = script_comments(line, &ScriptSyntax::SHELL);
            assert_eq!(!found.is_empty(), wanted, "{line}");
        }
    }

    #[test]
    fn a_text_between_two_marks_is_no_comment() {
        let source = "cat >a <<'EOF'\n# a title\nEOF\n# why\nread -r a <<<\"$b\"\n# more\n";
        assert_eq!(script_comments(source, &ScriptSyntax::SHELL), [4, 6]);
    }

    #[test]
    fn every_language_has_its_own_marks() {
        for (line, syntax) in [
            ("; why", ScriptSyntax::NSIS),
            ("<# why", ScriptSyntax::POWER_SHELL),
            ("    \"\"\"What it does.\"\"\"", ScriptSyntax::PYTHON),
        ] {
            assert_eq!(script_comments(line, &syntax), [1], "{line}");
            assert!(script_comments(line, &ScriptSyntax::SHELL).is_empty());
        }
    }
}
