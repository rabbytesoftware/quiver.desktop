use crate::domain::{ArrowDetail, LastReturn};
use crate::settings::Release;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadRow {
    pub commit: String,
    pub available: Option<Release>,
    pub last_run: Option<LastReturn>,
}

impl ReadRow {
    pub fn of(detail: ArrowDetail) -> Self {
        Self {
            commit: detail.installed_commit,
            available: detail.available.map(Release::from),
            last_run: detail.last_return,
        }
    }

    pub fn has_moved_from(
        &self,
        commit: &str,
    ) -> bool {
        !commit.is_empty() && !self.commit.is_empty() && self.commit != commit
    }
}
