use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::language::Language;

const MOST_FILES: usize = 15;

pub(super) fn crowded_folders(files: &[PathBuf]) -> Vec<String> {
    let mut folders: BTreeMap<&Path, usize> = BTreeMap::new();
    let is_rust = |file: &&PathBuf| Language::of(file) == Some(Language::Rust);
    for folder in files
        .iter()
        .filter(is_rust)
        .filter_map(|file| file.parent())
    {
        *folders.entry(folder).or_default() += 1;
    }
    let crowded = folders.into_iter().filter(|(_, count)| *count > MOST_FILES);
    crowded
        .map(|(folder, count)| {
            let folder = folder.display();
            format!("{folder}: {count} source files (at most {MOST_FILES})")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(count: usize) -> Vec<PathBuf> {
        let numbered = (0..count).map(|n| PathBuf::from(format!("src/a/page_{n}.rs")));
        numbered.chain(["src/a/page.py".into()]).collect()
    }

    #[test]
    fn a_folder_with_too_many_source_files_is_named() {
        assert!(crowded_folders(&files(MOST_FILES)).is_empty());
        assert_eq!(
            crowded_folders(&files(MOST_FILES + 1)),
            ["src/a: 16 source files (at most 15)"]
        );
    }
}
