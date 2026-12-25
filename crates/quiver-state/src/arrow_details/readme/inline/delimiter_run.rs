use super::skipping::{after_what_stands_at, run_of};

const UNDERLINE: char = '_';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DelimiterRun {
    pub at: usize,
    pub marks: usize,
    pub opens: bool,
    pub closes: bool,
}

fn is_space(beside: Option<char>) -> bool {
    beside.is_none_or(char::is_whitespace)
}

fn is_mark(beside: Option<char>) -> bool {
    beside.is_some_and(|letter| !letter.is_alphanumeric() && !letter.is_whitespace())
}

impl DelimiterRun {
    pub fn at(
        text: &str,
        at: usize,
        mark: char,
    ) -> Self {
        let marks = run_of(&text[at..], mark);
        let before = text[..at].chars().next_back();
        let after = text[at + marks..].chars().next();
        let is_left = !is_space(after) && (!is_mark(after) || is_space(before) || is_mark(before));
        let is_right = !is_space(before) && (!is_mark(before) || is_space(after) || is_mark(after));
        let is_free = mark != UNDERLINE;
        Self {
            at,
            marks,
            opens: is_left && (is_free || !is_right || is_mark(before)),
            closes: is_right && (is_free || !is_left || is_mark(after)),
        }
    }

    pub fn pairs_with(
        &self,
        later: &Self,
    ) -> bool {
        self.opens && later.closes && self.marks == later.marks
    }

    pub fn all_after(
        text: &str,
        start: usize,
        mark: char,
    ) -> Vec<Self> {
        let mut runs = Vec::new();
        let mut at = start;
        while at < text.len() {
            if !text[at..].starts_with(mark) {
                at = after_what_stands_at(text, at);
                continue;
            }
            let run = Self::at(text, at, mark);
            at += run.marks;
            runs.push(run);
        }
        runs.retain(|run| run.opens || run.closes);
        runs
    }
}
