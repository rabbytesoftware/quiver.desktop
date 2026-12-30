use super::ConsoleState;
use crate::console::selection::{Selected, Selecting, Step, TextPlace};
use crate::console::{ConsoleEntry, EntryText};

impl ConsoleState {
    pub fn select(
        &mut self,
        selected: Selected,
        step: Step,
    ) {
        self.selection = Some(Selecting::beginning(selected, step));
    }

    pub fn select_up_to(
        &mut self,
        other: Selected,
        step: Step,
    ) {
        let begins = Selecting::beginning(other, step);
        let selection = self.selection.map(|before| before.reaching(other));
        self.selection = Some(selection.unwrap_or(begins));
    }

    pub fn select_nothing(&mut self) {
        self.selection = None;
    }

    pub fn empty_origin(&self) -> Option<TextPlace> {
        let origin = self.selection?.origin;
        let is_empty = origin.first() == origin.last();
        is_empty.then_some(origin.first())
    }

    pub fn step(&self) -> Option<Step> {
        self.selection.map(|selection| selection.step)
    }

    pub fn selected(
        &self,
        text_of: impl Fn(&ConsoleEntry) -> EntryText,
    ) -> Option<Selected> {
        let selected = self.selection?.reached;
        let shows_something = match self.selected_entries() {
            [] => false,
            [only] => text_of(only).shows(&selected, only.id),
            _ => true,
        };
        shows_something.then_some(selected)
    }

    pub fn selected_entries(&self) -> &[ConsoleEntry] {
        self.selection.map_or(&[], |selection| {
            let selected = selection.reached;
            let (first, last) = (selected.first().entry, selected.last().entry);
            let starts = self.entries.partition_point(|entry| entry.id < first);
            let ends = self.entries.partition_point(|entry| entry.id <= last);
            &self.entries[starts..ends]
        })
    }

    pub(super) fn forget_a_selection_that_left(&mut self) {
        if self.selected_entries().is_empty() {
            self.selection = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::BUFFER_CAP;
    use super::*;
    use crate::console::{NewEntry, TextPlace};
    use crate::i18n::Translator;

    fn cmd(text: &str) -> NewEntry {
        NewEntry::Cmd {
            text: text.into(),
            at: 0,
        }
    }

    fn text_of(entry: &ConsoleEntry) -> EntryText {
        EntryText::of(entry, None, |_| 0, &Translator::default())
    }

    fn ids(state: &ConsoleState) -> Vec<u64> {
        let selected = state.selected_entries().iter();
        selected.map(|entry| entry.id).collect()
    }

    #[test]
    fn a_selection_stays_with_its_lines_and_shrinks_when_they_leave() {
        let place = |entry, at| TextPlace { entry, at };
        let mut s = ConsoleState::default();
        s.push(vec![cmd("a"), cmd("b"), cmd("c")]);
        let selected =
            Selected::nothing_at(place(1, 0)).reaching(Selected::nothing_at(place(2, 14)));
        s.select(selected, Step::Letters);
        for (more, wanted) in [(BUFFER_CAP - 3, vec![1, 2]), (1, vec![2]), (0, vec![2])] {
            s.push(vec![cmd("more"); more]);
            assert_eq!((s.selected(text_of), ids(&s)), (Some(selected), wanted));
        }
        s.push(vec![cmd("last")]);
        assert_eq!((s.selected(text_of), ids(&s)), (None, vec![]));
    }

    #[test]
    fn what_is_left_of_a_selection_without_a_letter_is_none() {
        let nothing_at = |entry, at| Selected::nothing_at(TextPlace { entry, at });
        let mut s = ConsoleState::default();
        s.push(vec![cmd("a"), cmd("b"), cmd("c")]);
        let selected = nothing_at(1, 4).reaching(nothing_at(2, 0));
        s.select(selected, Step::Letters);
        assert_eq!(s.selected(text_of), Some(selected));
        s.push(vec![cmd("more"); BUFFER_CAP - 2]);
        assert_eq!((s.selected(text_of), ids(&s)), (None, vec![2]));
    }
}
