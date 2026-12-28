use std::collections::BTreeMap;

use crate::arrow_details::removal::Removal;
use crate::arrow_details::tries::Tries;
use crate::domain::{ArrowDetail, ArrowEntry, Usage};
use crate::downloads::HostDownloads;

pub struct SettingsInput<'a> {
    pub host: &'a str,
    pub platform: &'a str,
    pub detail: &'a ArrowDetail,
    pub fresh_usage: Option<&'a Usage>,
    pub entries: &'a [ArrowEntry],
    pub downloads: &'a HostDownloads,
    pub tries: &'a Tries,
    pub dependents: &'a BTreeMap<String, Vec<String>>,
    pub has_allowed: bool,
    pub is_leaving: bool,
    pub removals: &'a BTreeMap<String, Removal>,
    pub offset_ms: fn(i64) -> i64,
}
