use std::collections::VecDeque;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct UnsavedFiles(VecDeque<String>);

impl UnsavedFiles {
    pub fn add(
        &mut self,
        name: String,
    ) {
        if !self.0.contains(&name) {
            self.0.push_back(name);
        }
    }

    pub fn told_now(&self) -> Option<&str> {
        self.0.front().map(String::as_str)
    }

    pub fn take_told(&mut self) -> Option<String> {
        self.0.pop_front()
    }

    pub fn waiting(&self) -> impl Iterator<Item = &str> {
        self.0.iter().skip(1).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_told_in_turn_and_none_twice_at_once() {
        let mut unsaved = UnsavedFiles::default();
        assert_eq!(unsaved.told_now(), None);
        for name in ["a", "b", "a", "c", "b"] {
            unsaved.add(name.to_owned());
        }
        assert_eq!(unsaved.told_now(), Some("a"));
        assert_eq!(unsaved.waiting().collect::<Vec<_>>(), ["b", "c"]);
        assert_eq!(unsaved.take_told().as_deref(), Some("a"));
        assert_eq!(unsaved.told_now(), Some("b"));
        unsaved.add("a".to_owned());
        assert_eq!(unsaved.waiting().collect::<Vec<_>>(), ["c", "a"]);
    }
}
