use crate::console::frames::parse_rfc3339_ms;
use crate::domain::{ArrowDetail, LastReturn};
use crate::settings::Release;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadRow {
    pub commit: String,
    pub installed_at: Option<i64>,
    pub available: Option<Release>,
    pub last_run: Option<LastReturn>,
}

impl ReadRow {
    pub fn of(detail: ArrowDetail) -> Self {
        Self {
            commit: detail.installed_commit,
            installed_at: detail.installed_at.as_deref().and_then(parse_rfc3339_ms),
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

    pub fn was_installed_after(
        &self,
        moment: Option<i64>,
    ) -> bool {
        self.installed_at.is_some() && moment.is_some() && self.installed_at > moment
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_has_moved_only_when_both_commits_are_known() {
        let row = |commit: &str| ReadRow {
            commit: commit.into(),
            ..ReadRow::default()
        };
        for (before, now, has_moved) in [
            ("a1", "b2", true),
            ("a1", "a1", false),
            ("", "b2", false),
            ("a1", "", false),
        ] {
            assert_eq!(row(now).has_moved_from(before), has_moved, "{before} {now}");
        }
    }
}
