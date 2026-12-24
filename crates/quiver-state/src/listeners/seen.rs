use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Seen {
    pub(super) library: Option<BTreeSet<String>>,
    pub(super) has_queue: bool,
}
