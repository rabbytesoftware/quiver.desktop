use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::reply::PageReply;

#[derive(Clone, Default)]
pub(super) struct Waiting {
    replies: Arc<Mutex<HashMap<u64, PageReply>>>,
    last: Arc<AtomicU64>,
}

impl Waiting {
    pub fn keep(
        &self,
        reply: PageReply,
    ) -> u64 {
        let id = self.last.fetch_add(1, Ordering::Relaxed);
        self.replies().insert(id, reply);
        id
    }

    pub fn take(
        &self,
        id: u64,
    ) -> Option<PageReply> {
        self.replies().remove(&id)
    }

    fn replies(&self) -> MutexGuard<'_, HashMap<u64, PageReply>> {
        self.replies.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
