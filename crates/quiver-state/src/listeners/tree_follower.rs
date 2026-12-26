use std::sync::{Arc, Mutex, PoisonError};

use crate::library::merging::{CatalogUpdate, LibraryRead, ReplacedRow};
use crate::library::LibraryStore;
use crate::store::ArrowStore;

#[derive(Clone)]
pub(super) struct TreeFollower {
    arrows: ArrowStore,
    library: LibraryStore,
    host: String,
    replaced: Arc<Mutex<Vec<ReplacedRow>>>,
}

impl TreeFollower {
    pub(super) fn new(
        arrows: ArrowStore,
        library: LibraryStore,
        host: &str,
    ) -> Self {
        Self {
            arrows,
            library,
            host: host.into(),
            replaced: Arc::default(),
        }
    }

    pub(super) fn host(&self) -> &str {
        &self.host
    }

    pub(super) fn replaced(
        &self,
        before: &str,
        now: &str,
    ) {
        self.replaced
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(ReplacedRow {
                before: before.into(),
                now: now.into(),
            });
    }

    fn take_replaced(&self) -> Vec<ReplacedRow> {
        std::mem::take(&mut *self.replaced.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub(super) fn follow(
        &self,
        read: LibraryRead<'_>,
    ) {
        let (status, arrows) = self.arrows.with_status();
        self.library.follow(&CatalogUpdate {
            host: &self.host,
            status,
            arrows: &arrows,
            replaced: &self.take_replaced(),
            read,
        });
    }

    pub(super) fn read_again(&self) {
        self.arrows.refresh_catalog();
    }
}
