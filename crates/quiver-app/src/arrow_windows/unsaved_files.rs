use std::collections::VecDeque;

const MOST_AT_ONCE: usize = 5;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct UnsavedFiles(VecDeque<String>);

impl UnsavedFiles {
    pub fn add(
        &mut self,
        line: String,
    ) {
        if self.0.contains(&line) {
            return;
        }
        if self.0.len() >= MOST_AT_ONCE {
            log::warn!("too many files weren't saved to tell each: {line:?}");
            return;
        }
        self.0.push_back(line);
    }

    pub fn told_now(&self) -> Option<&str> {
        self.0.front().map(String::as_str)
    }

    pub fn take_told(&mut self) -> Option<String> {
        self.0.pop_front()
    }

    pub fn untold(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_more_than_the_limit_wait_and_one_that_was_told_makes_room() {
        let mut unsaved = UnsavedFiles::default();
        let lines: Vec<String> = (0..=MOST_AT_ONCE).map(|line| line.to_string()).collect();
        for line in &lines {
            unsaved.add(line.clone());
        }
        let left: Vec<_> = unsaved.untold().collect();
        assert_eq!(left, lines[..MOST_AT_ONCE]);
        assert_eq!(unsaved.take_told().as_ref(), lines.first());
        unsaved.add(lines[MOST_AT_ONCE].clone());
        let left: Vec<_> = unsaved.untold().collect();
        assert_eq!(left, lines[1..]);
    }

    #[test]
    fn files_are_told_in_turn_and_none_twice_at_once() {
        let mut unsaved = UnsavedFiles::default();
        assert_eq!(unsaved.told_now(), None);
        for line in ["a", "b", "a", "c", "b"] {
            unsaved.add(line.to_owned());
        }
        assert_eq!(unsaved.told_now(), Some("a"));
        assert_eq!(unsaved.untold().collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(unsaved.take_told().as_deref(), Some("a"));
        assert_eq!(unsaved.told_now(), Some("b"));
        unsaved.add("a".to_owned());
        assert_eq!(unsaved.untold().collect::<Vec<_>>(), ["b", "c", "a"]);
    }
}
