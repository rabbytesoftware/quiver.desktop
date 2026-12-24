use std::collections::VecDeque;

const MOST_AT_ONCE: usize = 5;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct UnsavedFiles(VecDeque<String>);

impl UnsavedFiles {
    pub fn add(
        &mut self,
        name: String,
    ) {
        if self.0.contains(&name) {
            return;
        }
        if self.0.len() >= MOST_AT_ONCE {
            log::warn!("too many files weren't saved to tell each: {name:?}");
            return;
        }
        self.0.push_back(name);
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
        let names: Vec<String> = (0..=MOST_AT_ONCE).map(|name| name.to_string()).collect();
        for name in &names {
            unsaved.add(name.clone());
        }
        let left: Vec<_> = unsaved.untold().collect();
        assert_eq!(left, names[..MOST_AT_ONCE]);
        assert_eq!(unsaved.take_told().as_ref(), names.first());
        unsaved.add(names[MOST_AT_ONCE].clone());
        let left: Vec<_> = unsaved.untold().collect();
        assert_eq!(left, names[1..]);
    }

    #[test]
    fn files_are_told_in_turn_and_none_twice_at_once() {
        let mut unsaved = UnsavedFiles::default();
        assert_eq!(unsaved.told_now(), None);
        for name in ["a", "b", "a", "c", "b"] {
            unsaved.add(name.to_owned());
        }
        assert_eq!(unsaved.told_now(), Some("a"));
        assert_eq!(unsaved.untold().collect::<Vec<_>>(), ["a", "b", "c"]);
        assert_eq!(unsaved.take_told().as_deref(), Some("a"));
        assert_eq!(unsaved.told_now(), Some("b"));
        unsaved.add("a".to_owned());
        assert_eq!(unsaved.untold().collect::<Vec<_>>(), ["b", "c", "a"]);
    }
}
