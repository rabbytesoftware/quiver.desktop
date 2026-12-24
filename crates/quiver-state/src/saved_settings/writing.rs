use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Writing {
    pub(super) removed_hosts: BTreeSet<String>,
}
