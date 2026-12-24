use crate::console::frames::parse_rfc3339_ms;
use crate::domain::ArrowDetail;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledRow {
    pub commit: String,
    pub installed_at: Option<i64>,
    pub is_behind: bool,
}

impl InstalledRow {
    pub fn of(detail: &ArrowDetail) -> Self {
        Self {
            commit: detail.installed_commit.clone(),
            installed_at: detail.installed_at.as_deref().and_then(parse_rfc3339_ms),
            is_behind: detail.available.is_some(),
        }
    }

    pub fn unread() -> Self {
        Self {
            commit: String::new(),
            installed_at: None,
            is_behind: true,
        }
    }

    pub fn is_installed_after(
        &self,
        moment: Option<i64>,
    ) -> bool {
        self.installed_at.is_some() && moment.is_some() && self.installed_at > moment
    }
}
