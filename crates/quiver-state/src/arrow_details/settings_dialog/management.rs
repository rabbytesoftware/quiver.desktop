use crate::arrow_details::removal::{offered_removals, Removal};
use crate::arrow_details::status::RunState;
use crate::domain::{ArrowDetail, ArrowEntry, DownloadJob};
use crate::extensions::has_installed_version;
use crate::namespace::bare_namespace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Management {
    pub removal: Removal,
    pub used_by: usize,
}

fn used_by(
    detail: &ArrowDetail,
    entries: &[ArrowEntry],
) -> usize {
    if !RunState::from(detail.state).is_installed() {
        return 0;
    }
    detail
        .dependents
        .iter()
        .filter(|dependent| has_installed_version(entries, bare_namespace(dependent)))
        .count()
}

impl Management {
    pub fn all_of(
        detail: &ArrowDetail,
        job: Option<&DownloadJob>,
        entries: &[ArrowEntry],
    ) -> Vec<Self> {
        let used_by = used_by(detail, entries);
        offered_removals(detail, job)
            .into_iter()
            .map(|removal| Self { removal, used_by })
            .collect()
    }

    pub fn is_possible(self) -> bool {
        self.used_by == 0
    }
}
