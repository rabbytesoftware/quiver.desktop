use std::collections::{BTreeMap, BTreeSet};

use super::{AskedSwitch, SecretName};

#[derive(Default)]
pub(super) struct Writing {
    pub(super) removals_under_way: BTreeSet<String>,
    pub(super) taken_back: BTreeSet<(String, String)>,
    pub(super) removed_hosts: BTreeSet<String>,
    pub(super) asked_switches: BTreeMap<(String, String), AskedSwitch>,
    pub(super) accounts_in_use: BTreeSet<SecretName>,
}
