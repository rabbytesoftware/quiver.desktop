use std::collections::BTreeSet;

use crate::arrow_details::tries::{ClosedRun, FailedTry};
use crate::domain::{ArrowDetail, ArrowEntry};
use crate::downloads::HostDownloads;

#[derive(Debug, Clone, Copy)]
pub struct PageInput<'a> {
    pub detail: &'a ArrowDetail,
    pub entries: &'a [ArrowEntry],
    pub downloads: &'a HostDownloads,
    pub platform: &'a str,
    pub other_host: Option<&'a str>,
    pub failed_try: Option<&'a FailedTry>,
    pub closed_runs: &'a BTreeSet<ClosedRun>,
}
