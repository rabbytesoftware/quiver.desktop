use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;

const OF_TESTS: [&str; 6] = [
    "tests",
    "testing",
    "test_support",
    "tests.rs",
    "testing.rs",
    "test_support.rs",
];
const TESTS_BELOW: &str = "#[cfg(test)]\nmod tests {";

#[derive(Debug, Default)]
pub struct RustFiles {
    pub files: Vec<(PathBuf, String)>,
}

impl RustFiles {
    pub fn all(roots: &[&Path]) -> Result<Self> {
        let mut found = Self::default();
        for root in roots {
            found.read(root)?;
        }
        Ok(found)
    }

    pub fn without_tests(roots: &[&Path]) -> Result<Self> {
        let mut found = Self::all(roots)?;
        found.files.retain(|(path, _)| !is_of_tests(path));
        for (_, text) in &mut found.files {
            if let Some(end) = text.find(TESTS_BELOW) {
                text.truncate(end);
            }
        }
        Ok(found)
    }

    fn read(
        &mut self,
        folder: &Path,
    ) -> Result<()> {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                self.read(&path)?;
                continue;
            }
            if path.extension().is_some_and(|extension| extension == "rs") {
                let text = fs::read_to_string(&path)?;
                self.files.push((path, text));
            }
        }
        Ok(())
    }
}

fn is_of_tests(path: &Path) -> bool {
    let mut parts = path.iter().filter_map(|part| part.to_str());
    parts.any(|part| OF_TESTS.contains(&part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tests_of_the_app_are_left_out_and_everything_else_is_read() {
        let folder = tempfile::tempdir().unwrap();
        let inline = format!("shown {TESTS_BELOW} hidden }}");
        for (name, text) in [
            ("page.rs", inline.as_str()),
            ("rows/tests.rs", "hidden"),
            ("rows/test_support.rs", "hidden"),
            ("rows/test_support/card.rs", "hidden"),
            ("rows/mod.rs", "rows"),
            ("notes.md", "no source"),
        ] {
            let path = folder.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let texts = |found: RustFiles| {
            let mut texts: Vec<_> = found.files.into_iter().map(|(_, text)| text).collect();
            texts.sort();
            texts
        };
        let read = RustFiles::without_tests(&[folder.path()]).unwrap();
        assert_eq!(texts(read), ["rows", "shown "]);
        assert_eq!(RustFiles::all(&[folder.path()]).unwrap().files.len(), 5);
    }
}
