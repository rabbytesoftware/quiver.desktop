use std::collections::HashSet;
use std::sync::Mutex;

use tokio::sync::Notify;

#[derive(Default)]
pub(super) struct Fired {
    pub(super) names: Mutex<HashSet<String>>,
    pub(super) changed: Notify,
}
