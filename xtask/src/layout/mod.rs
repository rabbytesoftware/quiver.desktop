mod blanked;
mod comments;
mod folders;
mod language;
mod markup_comments;
mod piece;
mod rust_code;
mod script_comments;
mod script_syntax;
mod silenced_lints;
mod size_and_name;
mod types;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

use comments::lines_with_comments;
use folders::crowded_folders;
use language::Language;
use silenced_lints::lines_that_silence_a_lint;
use size_and_name::{banned_name, too_long};
use types::types_in;

pub fn check_layout() -> Result<()> {
    let files = files_of_the_repository()?;
    let mut problems = crowded_folders(&files);
    for path in files {
        let Some(language) = Language::of(&path) else {
            continue;
        };
        let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        let found = problems_in(&path, language, &text);
        problems.extend(found.map(|problem| format!("{}{problem}", path.display())));
    }
    if problems.is_empty() {
        println!("check-layout: ok");
        return Ok(());
    }
    bail!("layout violations:\n  {}", problems.join("\n  "))
}

fn files_of_the_repository() -> Result<Vec<PathBuf>> {
    let listed = Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .output()?;
    if !listed.status.success() {
        bail!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&listed.stderr)
        );
    }
    let listed = String::from_utf8(listed.stdout)?;
    let paths = listed.lines().map(PathBuf::from);
    Ok(paths.filter(|path| path.is_file()).collect())
}

fn problems_in(
    path: &Path,
    language: Language,
    text: &str,
) -> impl Iterator<Item = String> {
    let comments = lines_with_comments(language, text)
        .into_iter()
        .map(|line| format!(":{line}: a comment"));
    let of_rust = match language {
        Language::Rust => problems_of_rust(path, text),
        _ => Vec::new(),
    };
    comments.chain(of_rust)
}

fn problems_of_rust(
    path: &Path,
    text: &str,
) -> Vec<String> {
    let mut problems: Vec<_> = [banned_name(path), too_long(text)]
        .into_iter()
        .flatten()
        .collect();
    let silenced = lines_that_silence_a_lint(text).into_iter();
    problems.extend(silenced.map(|line| format!(":{line}: an allow or expect attribute")));
    let types = types_in(text);
    if types.len() > 1 {
        problems.push(format!(": {} types ({})", types.len(), types.join(", ")));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(
        path: &str,
        text: &str,
    ) -> Vec<String> {
        let path = Path::new(path);
        problems_in(path, Language::of(path).unwrap(), text).collect()
    }

    #[test]
    fn a_file_that_keeps_the_rules_has_no_problem() {
        let text = "pub struct Page;\n\n#[cfg(test)]\nmod tests {\n    struct Host;\n}\n";
        assert!(problems("crates/a/src/page.rs", text).is_empty());
    }

    #[test]
    fn everything_that_breaks_a_rule_is_named_with_its_place() {
        let text = "// why\n#[allow(dead_code)]\nstruct One;\nenum Two {}\n";
        assert_eq!(
            problems("crates/a/src/utils.rs", text),
            [
                ":1: a comment",
                ": banned module name `utils`",
                ":2: an allow or expect attribute",
                ": 2 types (One, Two)",
            ]
        );
    }

    #[test]
    fn only_rust_has_the_rules_of_rust() {
        assert_eq!(problems("utils.sh", "a=1\n# why\n"), [":2: a comment"]);
    }
}
