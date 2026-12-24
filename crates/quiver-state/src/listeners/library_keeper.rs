use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::seen::Seen;
use super::tree_follower::TreeFollower;
use crate::domain::DownloadJob;
use crate::downloads::DownloadStore;
use crate::library::merging::LibraryRead;
use crate::saved_settings::SavedSettings;
use crate::version_switch::switching;

#[derive(Clone)]
pub(super) struct LibraryKeeper {
    saved: SavedSettings,
    downloads: DownloadStore,
    tree: TreeFollower,
    host: String,
    seen: Arc<Mutex<Seen>>,
}

impl LibraryKeeper {
    pub(super) fn new(
        saved: SavedSettings,
        downloads: DownloadStore,
        tree: TreeFollower,
    ) -> Self {
        Self {
            saved,
            downloads,
            host: tree.host().into(),
            tree,
            seen: Arc::default(),
        }
    }

    pub(super) fn host(&self) -> &str {
        &self.host
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn settle(&self) {
        let keeper = self.clone();
        tokio::task::spawn_blocking(move || keeper.saved.settle(&keeper.host));
    }

    fn finish(
        &self,
        changed: crate::Result<()>,
    ) {
        if let Err(err) = changed {
            log::error!("saved settings: {err}");
        }
        self.settle();
    }

    pub(super) fn replaced(
        &self,
        old: &str,
        new: &str,
    ) {
        let mut seen = self.seen();
        if let Some(library) = &mut seen.library {
            library.remove(old);
            library.insert(new.into());
        }
        self.tree.replaced(old, new);
        self.finish(self.saved.move_to(&self.host, old, new));
    }

    pub(super) fn removed(
        &self,
        arrow: &str,
    ) {
        let mut seen = self.seen();
        if let Some(library) = &mut seen.library {
            library.remove(arrow);
        }
        self.finish(self.saved.forget(&self.host, arrow));
    }

    pub(super) fn library_is_unknown(&self) {
        *self.seen() = Seen::default();
    }

    pub(super) fn queue_is_unknown(&self) {
        self.seen().has_queue = false;
    }

    fn jobs(&self) -> Vec<DownloadJob> {
        self.downloads.of(&self.host).queue.jobs
    }

    fn follow(
        &self,
        seen: &Seen,
    ) {
        match seen.is_decided {
            true => self.tree.follow(LibraryRead::Live(&self.jobs())),
            false => self.tree.follow(LibraryRead::WithoutQueue),
        }
    }

    pub(super) fn library_changed(&self) {
        self.follow(&self.seen());
    }

    pub(super) fn library_was_read(
        &self,
        library: BTreeSet<String>,
    ) {
        let mut seen = self.seen();
        seen.library = Some(library);
        seen.is_decided = false;
        self.catch_up(&mut seen);
    }

    pub(super) fn queue_was_read(&self) {
        let mut seen = self.seen();
        seen.has_queue = true;
        self.catch_up(&mut seen);
        if seen.half_done.is_subset(&switching(&self.jobs())) {
            return;
        }
        seen.half_done.clear();
        seen.is_decided = false;
        drop(seen);
        self.tree.read_again();
    }

    fn catch_up(
        &self,
        seen: &mut Seen,
    ) {
        if !seen.has_queue {
            return self.follow(seen);
        }
        let Some(library) = seen.library.take() else {
            return;
        };
        let jobs = self.jobs();
        self.tree.follow(LibraryRead::Complete(&jobs));
        self.finish(self.saved.keep_library(&self.host, &library, &jobs));
        seen.is_decided = true;
        seen.half_done = &switching(&jobs) - &library;
    }
}
