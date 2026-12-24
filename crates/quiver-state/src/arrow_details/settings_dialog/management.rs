use crate::arrow_details::removal::{offered_removal, Removal};
use crate::domain::{ArrowDetail, ArrowEntry, DownloadJob};
use crate::extensions::has_installed_version;
use crate::namespace::bare_namespace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Management {
    pub removal: Removal,
    pub used_by: usize,
}

impl Management {
    pub fn of(
        detail: &ArrowDetail,
        job: Option<&DownloadJob>,
        entries: &[ArrowEntry],
    ) -> Option<Self> {
        let removal = offered_removal(detail, job)?;
        let used_by = detail
            .dependents
            .iter()
            .filter(|dependent| has_installed_version(entries, bare_namespace(dependent)))
            .count();
        Some(Self { removal, used_by })
    }

    pub fn is_possible(self) -> bool {
        self.removal != Removal::Uninstall || self.used_by == 0
    }
}
