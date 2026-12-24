use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::seen::Seen;
use crate::downloads::DownloadStore;
use crate::saved_settings::SavedSettings;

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

    pub(super) fn connected(
        &self,
        listed: &BTreeSet<String>,
    ) {
        self.saved.end_removals(listed);
        drop(self.saved.clean_up_every_host());
    }

    fn finish(
        &self,
        changed: crate::Result<()>,
    ) {
        if let Err(err) = changed {
            log::error!("saved settings: {err}");
        }
        drop(self.saved.clean_up(&self.host));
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
        self.finish(self.saved.keep_library(&self.host, &library, &jobs));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;
    use crate::domain::{ArrowVariable, VariableType, LOCAL_CONNECTION_ID};
    use crate::saved_settings::{MemorySecrets, MemorySettingsFile, SavedArrow};

    fn token() -> ArrowVariable {
        ArrowVariable {
            name: "TOKEN".into(),
            description: String::new(),
            var_type: VariableType::String,
            default: None,
            values: None,
            min: None,
            max: None,
            sensitive: Some(true),
        }
    }

    #[tokio::test]
    async fn messages_are_followed_at_once_while_the_keychain_is_silent() {
        let (secrets, token) = (MemorySecrets::default(), token());
        let file = Arc::new(MemorySettingsFile::default());
        let saved = SavedSettings::new(file, Arc::new(secrets.clone()));
        let save = |arrow| saved.save(LOCAL_CONNECTION_ID, arrow, &token, "one");
        save("a@v0").await.unwrap();
        let keeper =
            SettingsKeeper::new(saved.clone(), DownloadStore::default(), LOCAL_CONNECTION_ID);
        let (go, wait_go) = mpsc::channel::<()>();
        secrets.before_next_use(move || wait_go.recv().unwrap());
        let follow = async {
            keeper.replaced("a@v0", "a@v1");
            assert!(!saved.of(LOCAL_CONNECTION_ID, "a@v1").accounts.is_empty());
            keeper.removed("a@v1");
            for arrow in ["a@v0", "a@v1"] {
                assert_eq!(saved.of(LOCAL_CONNECTION_ID, arrow), SavedArrow::default());
            }
            go.send(()).unwrap();
        };
        let (written, ()) = tokio::join!(save("b@v0"), follow);
        written.unwrap();
        saved.clean_up_every_host().await.unwrap();
        assert_eq!(secrets.all().len(), 1);
    }
}
