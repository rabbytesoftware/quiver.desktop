use crate::arrow_details::banner::UNINSTALL;
use crate::arrow_details::removal::Removal;
use crate::domain::{ArrowEntry, ArrowState, LastReturn};

pub(super) struct RemovalUnderWay {
    pub number: u64,
    pub arrow: String,
    pub removal: Removal,
    pub accepted_after_read: Option<u64>,
    pub has_moved: bool,
    was_listed: bool,
    last_return: Option<LastReturn>,
}

impl RemovalUnderWay {
    pub fn new(
        number: u64,
        arrow: &str,
        removal: Removal,
        row: Option<&ArrowEntry>,
    ) -> Self {
        Self {
            number,
            arrow: arrow.into(),
            removal,
            accepted_after_read: None,
            has_moved: false,
            was_listed: row.is_some(),
            last_return: row.and_then(|row| row.last_return.clone()),
        }
    }

    fn has_failed_in(
        &self,
        row: &ArrowEntry,
    ) -> bool {
        let last = row.last_return.as_ref();
        last != self.last_return.as_ref()
            && last.is_some_and(|last| last.method_name() == UNINSTALL)
    }

    pub fn ends_with_read(
        &self,
        read: u64,
    ) -> bool {
        self.accepted_after_read.is_some_and(|before| read > before)
    }

    pub fn is_told_by(
        &self,
        row: Option<&ArrowEntry>,
    ) -> bool {
        let Some(row) = row else {
            return self.was_listed;
        };
        if self.removal == Removal::RemoveFromLibrary || row.awaits_state {
            return false;
        }
        let is_leaving = row.state == ArrowState::Uninstalling || !row.state.is_installed();
        is_leaving || self.has_failed_in(row)
    }
}
