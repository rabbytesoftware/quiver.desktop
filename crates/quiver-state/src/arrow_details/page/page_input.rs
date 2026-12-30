use std::collections::BTreeSet;

use crate::arrow_details::tries::ClosedRun;
use crate::domain::{ArrowDetail, ArrowEntry};
use crate::downloads::HostDownloads;

#[derive(Debug, Clone, Copy)]
pub struct PageInput<'a> {
    pub detail: &'a ArrowDetail,
    pub entries: &'a [ArrowEntry],
    pub downloads: &'a HostDownloads,
    pub platform: &'a str,
    pub closed_runs: &'a BTreeSet<ClosedRun>,
}
