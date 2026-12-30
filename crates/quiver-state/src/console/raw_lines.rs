use std::collections::VecDeque;

use super::state::BUFFER_CAP;

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub(super) struct RawLines {
    since_the_cursor: VecDeque<String>,
    expected_again: VecDeque<String>,
}

impl RawLines {
    pub(super) fn replay_begins(&mut self) {
        self.expected_again = self.since_the_cursor.clone();
    }

    pub(super) fn replay_ended(&mut self) {
        self.expected_again.clear();
    }

    pub(super) fn cursor_moved(&mut self) {
        *self = Self::default();
    }

    pub(super) fn unseen(
        &mut self,
        text: String,
    ) -> Option<String> {
        let mut expected = self.expected_again.iter();
        if let Some(at) = expected.position(|line| *line == text) {
            self.expected_again.remove(at);
            return None;
        }
        self.since_the_cursor.push_back(text.clone());
        if self.since_the_cursor.len() > BUFFER_CAP {
            self.since_the_cursor.pop_front();
        }
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unseen(
        lines: &mut RawLines,
        texts: &[&str],
    ) -> Vec<String> {
        let texts = texts.iter().map(|text| (*text).to_owned());
        texts.filter_map(|text| lines.unseen(text)).collect()
    }

    #[test]
    fn a_replay_brings_only_what_was_not_shown_since_the_cursor() {
        let mut lines = RawLines::default();
        assert_eq!(unseen(&mut lines, &["a", "b", "a"]), ["a", "b", "a"]);
        lines.replay_begins();
        assert_eq!(unseen(&mut lines, &["a", "b", "a", "a", "c"]), ["a", "c"]);
        lines.replay_begins();
        lines.replay_ended();
        assert_eq!(unseen(&mut lines, &["b"]), ["b"]);
    }

    #[test]
    fn what_stands_before_the_cursor_is_never_expected_again() {
        let mut lines = RawLines::default();
        unseen(&mut lines, &["a"]);
        lines.cursor_moved();
        lines.replay_begins();
        assert_eq!(unseen(&mut lines, &["a"]), ["a"]);
    }

    #[test]
    fn no_more_is_remembered_than_is_shown() {
        let mut lines = RawLines::default();
        for _ in 0..=BUFFER_CAP {
            lines.unseen("a".into());
        }
        assert_eq!(lines.since_the_cursor.len(), BUFFER_CAP);
    }
}
