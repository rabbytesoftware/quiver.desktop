use super::Release;
use crate::domain::ArrowState;

pub(super) struct UpdateFacts<'a> {
    pub installed: &'a Release,
    pub available: Option<&'a Release>,
    pub state: ArrowState,
    pub is_checked: bool,
    pub is_update_sent: bool,
    pub is_check_sent: bool,
    pub has_check_failed: bool,
    pub problem: Option<&'a str>,
}
