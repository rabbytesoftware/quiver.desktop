use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Seen {
    pub(super) library: Option<BTreeSet<String>>,
    pub(super) has_queue: bool,
    pub(super) is_decided: bool,
    pub(super) half_done: BTreeSet<String>,
}
