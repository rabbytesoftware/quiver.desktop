use crate::downloads::DownloadStore;
use crate::saved_settings::{SavedSettings, SettingsError};
use crate::store::ArrowStore;

#[derive(Clone)]
pub(super) struct SettingsKeeper {
    saved: SavedSettings,
    arrows: ArrowStore,
    downloads: DownloadStore,
    host: String,
}

impl SettingsKeeper {
    pub(super) fn new(
        saved: SavedSettings,
        arrows: ArrowStore,
        downloads: DownloadStore,
        host: &str,
    ) -> Self {
        Self {
            saved,
            arrows,
            downloads,
            host: host.into(),
        }
    }

    pub(super) fn host(&self) -> &str {
        &self.host
    }

    pub(super) fn settle(&self) {
        let keeper = self.clone();
        tokio::task::spawn_blocking(move || keeper.saved.settle(&keeper.host));
    }

    fn finish(
        &self,
        changed: Result<(), SettingsError>,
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
        self.finish(self.saved.move_to(&self.host, old, new));
    }

    pub(super) fn removed(
        &self,
        arrow: &str,
    ) {
        self.finish(self.saved.forget(&self.host, arrow));
    }

    pub(super) fn follow_switches(&self) {
        let jobs = self.downloads.of(&self.host).queue.jobs;
        let in_library = |arrow: &str| self.arrows.entry(arrow).is_some();
        for (old, new) in self.saved.missed_switches(&self.host, &jobs, in_library) {
            self.replaced(old, new);
        }
    }
}
