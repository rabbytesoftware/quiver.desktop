use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::downloads::DownloadStore;
use crate::saved_settings::SavedSettings;

#[derive(Default)]
struct Seen {
    library: Option<BTreeSet<String>>,
    has_queue: bool,
}

#[derive(Clone)]
pub(super) struct SettingsKeeper {
    saved: SavedSettings,
    downloads: DownloadStore,
    host: String,
    seen: Arc<Mutex<Seen>>,
}

impl SettingsKeeper {
    pub(super) fn new(
        saved: SavedSettings,
        downloads: DownloadStore,
        host: &str,
    ) -> Self {
        Self {
            saved,
            downloads,
            host: host.into(),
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

    pub(super) fn library_was_read(
        &self,
        library: BTreeSet<String>,
    ) {
        let mut seen = self.seen();
        seen.library = Some(library);
        self.catch_up(&mut seen);
    }

    pub(super) fn queue_was_read(&self) {
        let mut seen = self.seen();
        seen.has_queue = true;
        self.catch_up(&mut seen);
    }

    fn catch_up(
        &self,
        seen: &mut Seen,
    ) {
        if !seen.has_queue {
            return;
        }
        let Some(library) = seen.library.take() else {
            return;
        };
        let jobs = self.downloads.of(&self.host).queue.jobs;
        let in_library = |arrow: &str| library.contains(arrow);
        for (old, new) in self.saved.missed_switches(&self.host, &jobs, in_library) {
            self.finish(self.saved.move_to(&self.host, old, new));
        }
        self.finish(self.saved.keep_library(&self.host, &library, &jobs));
    }
}
