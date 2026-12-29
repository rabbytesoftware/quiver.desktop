use std::collections::{BTreeMap, BTreeSet};

use crate::arrow_details::removal::Removal;
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{ArrowDetail, ArrowEntry, Usage};
use crate::downloads::HostDownloads;

pub struct SettingsInput<'a> {
    pub platform: &'a str,
    pub detail: &'a ArrowDetail,
    pub fresh_usage: Option<&'a Usage>,
    pub entries: &'a [ArrowEntry],
    pub downloads: &'a HostDownloads,
    pub closed_runs: &'a BTreeMap<String, BTreeSet<ClosedRun>>,
    pub dependents: &'a BTreeMap<String, Vec<String>>,
    pub has_allowed: bool,
    pub is_leaving: bool,
    pub removals: &'a BTreeMap<String, Removal>,
    pub offset_ms: fn(i64) -> i64,
}
