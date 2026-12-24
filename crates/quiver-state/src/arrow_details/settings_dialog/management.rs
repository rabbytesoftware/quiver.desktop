use crate::arrow_details::removal::{offered_removals, Removal};
use crate::domain::{ArrowDetail, ArrowEntry, DownloadJob};
use crate::extensions::has_installed_version;
use crate::namespace::bare_namespace;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Management {
    pub removals: Vec<Removal>,
    pub used_by: usize,
}

impl Management {
    pub fn of(
        detail: &ArrowDetail,
        job: Option<&DownloadJob>,
        entries: &[ArrowEntry],
    ) -> Option<Self> {
        let removals = offered_removals(detail, job);
        if removals.is_empty() {
            return None;
        }
        let used_by = detail
            .dependents
            .iter()
            .filter(|dependent| has_installed_version(entries, bare_namespace(dependent)))
            .count();
        Some(Self { removals, used_by })
    }

    pub fn is_possible(
        &self,
        removal: Removal,
    ) -> bool {
        removal != Removal::Uninstall || self.used_by == 0
    }
}
