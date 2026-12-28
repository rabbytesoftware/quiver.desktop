use super::{NewestJob, Release, RowReads};
use crate::domain::{ArrowState, LastReturn};

pub(super) struct UpdateFacts<'a> {
    pub installed: &'a Release,
    pub available: Option<&'a Release>,
    pub reads: &'a RowReads,
    pub state: ArrowState,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub has_check_failed: bool,
    pub newest_job: &'a NewestJob,
    pub failed_run: Option<&'a LastReturn>,
}
