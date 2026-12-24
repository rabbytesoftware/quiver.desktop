use super::{InstalledRow, NewestJob, Release};
use crate::arrow_details::invoke::ActionFailure;
use crate::domain::{ArrowState, LastReturn};

pub(super) struct UpdateFacts<'a> {
    pub installed: &'a Release,
    pub available: Option<&'a Release>,
    pub row: Option<&'a InstalledRow>,
    pub state: ArrowState,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub update_error: Option<&'a ActionFailure>,
    pub check_error: Option<&'a ActionFailure>,
    pub newest_job: &'a NewestJob,
    pub failed_run: Option<&'a LastReturn>,
}
