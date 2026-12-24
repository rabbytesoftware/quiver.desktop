use super::LastJob;
use crate::arrow_details::invoke::ActionFailure;
use crate::domain::{ArrowState, LastReturn};

pub(super) struct UpdateFacts<'a> {
    pub installed: &'a str,
    pub available: Option<&'a str>,
    pub state: ArrowState,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub update_error: Option<&'a ActionFailure>,
    pub check_error: Option<&'a ActionFailure>,
    pub last_job: &'a LastJob,
    pub failed_run: Option<&'a LastReturn>,
}
