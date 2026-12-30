use std::path::Path;

const HARD_LIMIT: usize = 500;
const BANNED_STEMS: [&str; 5] = ["utils", "util", "helpers", "common", "misc"];

pub(super) fn banned_name(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let is_banned = BANNED_STEMS.contains(&stem);
    is_banned.then(|| format!(": banned module name `{stem}`"))
}

pub(super) fn too_long(text: &str) -> Option<String> {
    let lines = text.lines().count();
    let is_too_long = lines > HARD_LIMIT;
    is_too_long.then(|| format!(": {lines} lines (hard limit {HARD_LIMIT})"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_says_nothing_is_banned() {
        assert!(banned_name(Path::new("crates/a/src/helpers.rs")).is_some());
        assert_eq!(banned_name(Path::new("crates/a/src/page.rs")), None);
    }

    #[test]
    fn the_limit_itself_is_allowed() {
        assert_eq!(too_long(&"a\n".repeat(HARD_LIMIT)), None);
        assert!(too_long(&"a\n".repeat(HARD_LIMIT + 1)).is_some());
    }
}
