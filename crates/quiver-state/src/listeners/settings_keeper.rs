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
        listed: BTreeSet<String>,
    ) {
        drop(self.saved.in_order(move |saved| {
            saved.end_removals(&listed);
            saved.settle_every_host();
        }));
    }

    fn change(
        &self,
        change: impl FnOnce(&SavedSettings, &str) -> crate::Result<()> + Send + 'static,
    ) {
        let host = self.host.clone();
        drop(self.saved.in_order(move |saved| {
            if let Err(err) = change(saved, &host) {
                log::error!("saved settings: {err}");
            }
            saved.settle(&host);
        }));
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
        let (old, new) = (old.to_string(), new.to_string());
        self.change(move |saved, host| saved.move_to(host, &old, &new));
    }

    pub(super) fn removed(
        &self,
        arrow: &str,
    ) {
        let mut seen = self.seen();
        if let Some(library) = &mut seen.library {
            library.remove(arrow);
        }
        let arrow = arrow.to_string();
        self.change(move |saved, host| saved.forget(host, &arrow));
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
        self.change(move |saved, host| saved.keep_library(host, &library, &jobs));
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
    async fn messages_never_wait_for_the_keychain_and_are_followed_in_order() {
        let secrets = MemorySecrets::default();
        let file = Arc::new(MemorySettingsFile::default());
        let saved = SavedSettings::new(file, Arc::new(secrets.clone()));
        let save = |arrow: &str, value: &str| {
            saved
                .save(LOCAL_CONNECTION_ID, arrow, &token(), value)
                .unwrap()
        };
        save("a@v0", "one");
        let before = saved.of(LOCAL_CONNECTION_ID, "a@v0");
        let keeper =
            SettingsKeeper::new(saved.clone(), DownloadStore::default(), LOCAL_CONNECTION_ID);
        let (asked, wait_asked) = mpsc::channel();
        let (go, wait_go) = mpsc::channel::<()>();
        secrets.before_next_use(move || {
            asked.send(()).unwrap();
            wait_go.recv().unwrap();
        });
        std::thread::scope(|threads| {
            threads.spawn(|| save("b@v0", "two"));
            wait_asked.recv().unwrap();
            keeper.replaced("a@v0", "a@v1");
            keeper.removed("a@v1");
            assert_eq!(saved.of(LOCAL_CONNECTION_ID, "a@v0"), before);
            go.send(()).unwrap();
        });
        saved.in_order(|_| ()).await.unwrap();
        for arrow in ["a@v0", "a@v1"] {
            assert_eq!(saved.of(LOCAL_CONNECTION_ID, arrow), SavedArrow::default());
        }
        let left: Vec<String> = secrets.all().into_values().collect();
        assert_eq!(left, ["two"]);
    }
}
