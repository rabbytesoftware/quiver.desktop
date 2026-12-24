use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Writing {
    pub(super) removals_under_way: BTreeSet<String>,
    pub(super) removed_hosts: BTreeSet<String>,
}
