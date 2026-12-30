use std::fs::{self, File, Metadata};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::private_place;

const CURRENT: &str = "quiver.log";
const PREVIOUS: &str = "quiver.old.log";
const LARGEST: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone)]
pub(super) struct LogFile {
    folder: PathBuf,
    largest: u64,
}

impl LogFile {
    pub fn in_folder(folder: &Path) -> Self {
        Self {
            folder: folder.to_owned(),
            largest: LARGEST,
        }
    }

    pub fn try_out(&self) -> io::Result<()> {
        self.open().map(drop)
    }

    pub fn append(
        &self,
        lines: &[String],
    ) -> usize {
        let Ok(mut file) = self.open() else {
            return 0;
        };
        lines
            .iter()
            .take_while(|line| self.put(&mut file, line).is_ok())
            .count()
    }

    fn put(
        &self,
        file: &mut File,
        line: &str,
    ) -> io::Result<()> {
        let line = format!("{line}\n");
        let length = line.len() as u64;
        if !self.has_room(&file.metadata()?, length) {
            *file = self.next_file(length)?;
        }
        file.write_all(line.as_bytes())
    }

    fn has_room(
        &self,
        file: &Metadata,
        length: u64,
    ) -> bool {
        file.len() + length <= self.largest
    }

    fn next_file(
        &self,
        length: u64,
    ) -> io::Result<File> {
        let there = self.open()?;
        if self.has_room(&there.metadata()?, length) {
            return Ok(there);
        }
        drop(there);
        self.turn_over()?;
        self.open()
    }

    fn turn_over(&self) -> io::Result<()> {
        let current = self.folder.join(CURRENT);
        fs::rename(&current, self.folder.join(PREVIOUS)).or_else(|_| fs::remove_file(&current))
    }

    fn open(&self) -> io::Result<File> {
        private_place::make_folder(&self.folder)?;
        private_place::open(&self.folder.join(CURRENT))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Setup {
        home: tempfile::TempDir,
        file: LogFile,
    }

    impl Setup {
        fn of(largest: u64) -> Self {
            let home = tempfile::tempdir().unwrap();
            let folder = home.path().join("state/quiver");
            Self {
                home,
                file: LogFile { folder, largest },
            }
        }

        fn append(
            &self,
            lines: &[&str],
        ) -> usize {
            let lines: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
            self.file.append(&lines)
        }

        fn read(
            &self,
            name: &str,
        ) -> Option<String> {
            fs::read_to_string(self.file.folder.join(name)).ok()
        }

        fn both(&self) -> (Option<String>, Option<String>) {
            (self.read(PREVIOUS), self.read(CURRENT))
        }
    }

    #[test]
    fn lines_are_added_to_what_is_there() {
        let setup = Setup::of(LARGEST);
        assert_eq!(setup.append(&["one", "two"]), 2);
        assert_eq!(setup.append(&["three"]), 1);
        assert_eq!(setup.both(), (None, Some("one\ntwo\nthree\n".to_owned())));
    }

    #[test]
    fn a_full_file_becomes_the_one_before_and_the_oldest_goes() {
        let setup = Setup::of(8);
        setup.append(&["one", "two"]);
        assert_eq!(setup.both(), (None, Some("one\ntwo\n".to_owned())));
        setup.append(&["three", "four"]);
        assert_eq!(
            setup.both(),
            (Some("three\n".to_owned()), Some("four\n".to_owned()))
        );
    }

    #[test]
    fn a_file_that_another_writer_turned_over_is_not_turned_over_again() {
        let setup = Setup::of(8);
        setup.append(&["one", "two"]);
        let mut opened_before = setup.file.open().unwrap();
        setup.append(&["three"]);
        setup.file.put(&mut opened_before, "x").unwrap();
        assert_eq!(
            setup.both(),
            (Some("one\ntwo\n".to_owned()), Some("three\nx\n".to_owned()))
        );
    }

    #[test]
    fn a_full_file_that_cannot_be_moved_starts_again() {
        let setup = Setup::of(8);
        setup.append(&["one", "two"]);
        fs::create_dir_all(setup.file.folder.join(PREVIOUS).join("taken")).unwrap();
        assert_eq!(setup.append(&["three"]), 1);
        assert_eq!(setup.read(CURRENT), Some("three\n".to_owned()));
    }

    #[test]
    fn a_folder_that_cannot_be_made_keeps_no_line() {
        let setup = Setup::of(LARGEST);
        assert!(setup.file.try_out().is_ok());
        fs::remove_dir_all(setup.home.path().join("state")).unwrap();
        fs::write(setup.home.path().join("state"), "a file").unwrap();
        assert!(setup.file.try_out().is_err());
        assert_eq!(setup.append(&["one", "two"]), 0);
        assert_eq!(setup.both(), (None, None));
    }
}
