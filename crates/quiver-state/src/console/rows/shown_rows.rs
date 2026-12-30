use super::RowsChange;
use crate::console::ConsoleState;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShownRows {
    revision: u64,
    last_id: u64,
    count: usize,
}

impl ShownRows {
    pub fn follow(
        &mut self,
        state: &ConsoleState,
    ) -> Option<RowsChange> {
        let before = std::mem::replace(self, Self::of(state));
        if before.revision != state.revision {
            return Some(RowsChange::Anew { count: self.count });
        }
        let kept = state
            .entries
            .partition_point(|entry| entry.id <= before.last_id);
        let change = RowsChange::Moved {
            dropped: before.count.saturating_sub(kept),
            added: self.count - kept,
        };
        (before != *self).then_some(change)
    }

    fn of(state: &ConsoleState) -> Self {
        Self {
            revision: state.revision,
            last_id: state.entries.last().map_or(0, |entry| entry.id),
            count: state.entries.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::{NewEntry, BUFFER_CAP};

    fn lines(count: usize) -> Vec<NewEntry> {
        vec![NewEntry::Raw("line".into()); count]
    }

    #[test]
    fn a_list_learns_what_left_at_its_start_and_what_came_at_its_end() {
        let mut state = ConsoleState::default();
        let mut shown = ShownRows::default();
        assert_eq!(shown.follow(&state), None);
        for (more, dropped) in [(3, 0), (BUFFER_CAP - 3, 0), (4, 4), (BUFFER_CAP + 1, 5000)] {
            state.push(lines(more));
            let added = more.min(BUFFER_CAP);
            assert_eq!(
                shown.follow(&state),
                Some(RowsChange::Moved { dropped, added })
            );
            assert_eq!(shown.follow(&state), None);
        }
    }

    #[test]
    fn what_was_cleared_or_belongs_to_another_core_starts_the_list_anew() {
        let mut state = ConsoleState::default();
        let mut shown = ShownRows::default();
        state.push(lines(3));
        shown.follow(&state);
        state.clear();
        state.push(lines(2));
        assert_eq!(shown.follow(&state), Some(RowsChange::Anew { count: 2 }));
        state.adopt("another");
        assert_eq!(shown.follow(&state), Some(RowsChange::Anew { count: 0 }));
    }
}
