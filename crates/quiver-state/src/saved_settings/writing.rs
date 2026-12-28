use std::collections::BTreeSet;

use super::SecretName;

#[derive(Default)]
pub(super) struct Writing {
    pub(super) removals_under_way: BTreeSet<String>,
    pub(super) taken_back: BTreeSet<(String, String)>,
    pub(super) removed_hosts: BTreeSet<String>,
    pub(super) accounts_in_use: BTreeSet<SecretName>,
}
