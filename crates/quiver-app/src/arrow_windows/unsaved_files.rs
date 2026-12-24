use std::collections::VecDeque;

use super::unsaved_file::UnsavedFile;

const MOST_AT_ONCE: usize = 5;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct UnsavedFiles(VecDeque<UnsavedFile>);

impl UnsavedFiles {
    pub fn add(
        &mut self,
        file: UnsavedFile,
    ) {
        if file.name.is_some() && self.0.contains(&file) {
            return;
        }
        if self.0.len() >= MOST_AT_ONCE {
            log::warn!("too many files weren't saved to tell each: {file:?}");
            return;
        }
        self.0.push_back(file);
    }

    pub fn told_now(&self) -> Option<&str> {
        self.0.front().map(|file| file.line.as_str())
    }

    pub fn take_told(&mut self) -> Option<UnsavedFile> {
        self.0.pop_front()
    }

    pub fn untold(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|file| file.line.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> UnsavedFile {
        UnsavedFile {
            name: Some(name.to_owned()),
            line: name.to_owned(),
        }
    }

    #[test]
    fn no_more_than_the_limit_wait_and_one_that_was_told_makes_room() {
        let mut unsaved = UnsavedFiles::default();
        let lines: Vec<String> = (0..=MOST_AT_ONCE).map(|line| line.to_string()).collect();
        for line in &lines {
            unsaved.add(named(line));
        }
        let left: Vec<_> = unsaved.untold().collect();
        assert_eq!(left, lines[..MOST_AT_ONCE]);
        assert_eq!(unsaved.take_told(), Some(named("0")));
        unsaved.add(named(&lines[MOST_AT_ONCE]));
        let left: Vec<_> = unsaved.untold().collect();
        assert_eq!(left, lines[1..]);
    }

    #[test]
    fn files_are_told_in_turn_and_none_that_has_a_name_twice_at_once() {
        let mut unsaved = UnsavedFiles::default();
        assert_eq!(unsaved.told_now(), None);
        for name in ["a", "b", "a"] {
            unsaved.add(named(name));
        }
        for _ in 0..2 {
            unsaved.add(UnsavedFile {
                name: None,
                line: "a file".to_owned(),
            });
        }
        assert_eq!(unsaved.told_now(), Some("a"));
        let untold: Vec<_> = unsaved.untold().collect();
        assert_eq!(untold, ["a", "b", "a file", "a file"]);
    }
}
