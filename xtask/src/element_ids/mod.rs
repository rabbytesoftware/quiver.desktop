mod asked_ids;
mod id_pattern;
mod known_ids;
mod rust_files;
mod string_literals;
mod text_constants;

use std::path::Path;

use anyhow::{bail, Result};

use asked_ids::asked_ids;
use id_pattern::IdPattern;
use known_ids::KnownIds;
use rust_files::RustFiles;
use string_literals::string_literals;
use text_constants::TextConstants;

const APP: [&str; 2] = ["crates/quiver-app/src", "crates/quiver-ui/src"];
const SCENARIOS: &str = "crates/quiver-e2e/tests";
const OTHER_NAMES: [&str; 5] = [
    "console.v1",
    "quiver.desktop",
    "quiver.old-",
    "quiver.sock",
    "state.dump",
];

pub fn check_element_ids() -> Result<()> {
    let app = RustFiles::without_tests(&APP.map(Path::new))?;
    let scenarios = RustFiles::all(&[Path::new(SCENARIOS)])?;
    let unknown = unknown_ids(&app, &scenarios);
    if unknown.is_empty() {
        println!("check-ids: ok");
        return Ok(());
    }
    bail!("ids the app never reports:\n  {}", unknown.join("\n  "))
}

fn unknown_ids(
    app: &RustFiles,
    scenarios: &RustFiles,
) -> Vec<String> {
    let known = KnownIds::of(app);
    let constants = TextConstants::of(scenarios);
    let mut unknown = Vec::new();
    for (path, text) in &scenarios.files {
        let asked = asked_ids(path, text, &constants);
        let written = written_ids(path, text, &constants, &known);
        let ids = asked.into_iter().chain(written);
        let nobody_reports = ids.filter(|id| !known.reports(id));
        unknown.extend(nobody_reports.map(|id| format!("{}: {id}", path.display())));
    }
    unknown.sort();
    unknown.dedup();
    unknown
}

fn written_ids(
    path: &Path,
    text: &str,
    constants: &TextConstants,
    known: &KnownIds,
) -> Vec<String> {
    let literals = string_literals(text).into_iter();
    let written = literals.flat_map(|literal| constants.written_out(path, &literal.text));
    written.filter(|id| is_an_id(id, known)).collect()
}

fn is_an_id(
    text: &str,
    known: &KnownIds,
) -> bool {
    IdPattern::is_written_like_one(text)
        && !OTHER_NAMES.contains(&text)
        && text
            .split_once('.')
            .is_some_and(|(root, _)| known.has_root(root))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn files(texts: &[(&str, &str)]) -> RustFiles {
        let files = texts
            .iter()
            .map(|(path, text)| (PathBuf::from(path), (*text).to_owned()))
            .collect();
        RustFiles { files }
    }

    fn app() -> RustFiles {
        files(&[
            (
                "page.rs",
                r#"pub const PAGE: &str = "arrow.settings"; probe("arrow.notice")"#,
            ),
            ("rows.rs", r#"let id = format!("{PAGE}.{}", section.id());"#),
            (
                "tiles.rs",
                r#"let id = format!("{screen}.tile.{}", ns); show("home.library")"#,
            ),
        ])
    }

    #[test]
    fn an_id_nobody_reports_is_named_with_its_file() {
        let scenarios = files(&[(
            "scenario.rs",
            r#"const GONE: &str = "arrow.problem"; app.node(&format!("{GONE}.close"));
               app.node("arrow.notice"); app.node("arrow.settings.version"); app.node("core.log");
               app.node(&format!("home.library.tile.{ns}")); app.node("home.recents.tile.a");"#,
        )]);
        assert_eq!(
            unknown_ids(&app(), &scenarios),
            [
                "scenario.rs: arrow.problem",
                "scenario.rs: arrow.problem.close",
                "scenario.rs: core.log",
                "scenario.rs: home.recents.tile.a",
            ]
        );
    }

    #[test]
    fn a_whole_family_that_is_gone_and_an_id_without_a_dot_are_named_too() {
        let scenarios = files(&[(
            "scenario.rs",
            r#"app.click("arrow-app.stop"); app.gone("consent"); app.node("home.library");"#,
        )]);
        assert_eq!(
            unknown_ids(&app(), &scenarios),
            ["scenario.rs: arrow-app.stop", "scenario.rs: consent"]
        );
    }

    #[test]
    fn the_start_of_several_ids_is_enough() {
        let asked = |prefix: &str| files(&[("scenario.rs", &format!("with_prefix({prefix:?})"))]);
        for (prefix, unknown) in [
            ("arrow.settings.", 0),
            ("arrow.not", 1),
            ("arrow.missing.", 1),
        ] {
            assert_eq!(
                unknown_ids(&app(), &asked(prefix)).len(),
                unknown,
                "{prefix}"
            );
        }
    }
}
