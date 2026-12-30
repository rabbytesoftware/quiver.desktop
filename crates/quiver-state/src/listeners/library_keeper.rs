mod seen;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::watch;

use self::seen::Seen;
use super::tree_follower::TreeFollower;
use crate::downloads::DownloadStore;
use crate::saved_settings::SavedSettings;
use crate::version_switch::Departure;

#[derive(Clone)]
pub(super) struct LibraryKeeper {
    saved: SavedSettings,
    downloads: DownloadStore,
    tree: TreeFollower,
    host: String,
    seen: Arc<Mutex<Seen>>,
    connection: Arc<watch::Sender<u64>>,
}

fn report(changed: crate::Result<()>) {
    if let Err(err) = changed {
        log::error!("saved settings: {err}");
    }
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
            connection: Arc::default(),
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
        report(changed);
        drop(self.saved.clean_up(&self.host));
    }

    fn departure_of(
        &self,
        arrow: &str,
        seen: &Seen,
    ) -> crate::Result<Departure> {
        let host = &self.host;
        let came = self.downloads.read(host, |downloads| {
            let is_installed = |row: &str| downloads.under_way.was_installed_beside(row, arrow);
            let came = seen.came().iter().filter(|row| !is_installed(row));
            came.cloned().collect()
        });
        self.saved
            .follow_departure(host, arrow, &seen.rows(), &came)
    }

    pub(super) fn removed_here(
        &self,
        arrow: &str,
    ) {
        self.seen().without(arrow);
        self.finish(self.saved.forget(&self.host, arrow));
        self.downloads.forget_runs_of(&self.host, arrow);
    }

    pub(super) fn departed(
        &self,
        arrow: &str,
    ) -> Option<String> {
        let mut seen = self.seen();
        seen.without(arrow);
        let departure = self.departure_of(arrow, &seen);
        self.downloads.forget_runs_of(&self.host, arrow);
        let next = match departure {
            Ok(Departure::SwitchedTo(next)) => Some(next),
            Ok(Departure::Left | Departure::Unclear) => None,
            Err(err) => {
                report(Err(err));
                None
            }
        };
        if let Some(next) = &next {
            self.tree.replaced(arrow, next);
        }
        drop(self.saved.clean_up(&self.host));
        next
    }

    pub(super) fn switched_from(
        &self,
        row: &str,
    ) -> Option<String> {
        self.saved.switched_from(&self.host, row)
    }

    pub(super) fn library_is_unknown(&self) {
        let mut seen = self.seen();
        *seen = Seen::default();
        self.connection.send_modify(|connection| *connection += 1);
    }

    pub(super) fn connection(&self) -> u64 {
        *self.connection.borrow()
    }

    pub(super) async fn wait_for_a_connection_after(
        &self,
        connection: u64,
    ) {
        let mut changes = self.connection.subscribe();
        changes.wait_for(|now| *now != connection).await.ok();
    }

    pub(super) fn library_changed(
        &self,
        rows: BTreeSet<String>,
    ) {
        self.seen().see(rows);
        self.tree.follow(&self.saved.switches(&self.host));
    }

    pub(super) fn library_was_read(
        &self,
        library: BTreeSet<String>,
    ) {
        let mut seen = self.seen();
        self.tree.follow(&self.saved.switches(&self.host));
        self.finish(self.saved.keep_library(&self.host, &library));
        seen.see(library);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;
    use crate::domain::{ArrowVariable, LastReturn, RuntimeUpdate, VariableType};
    use crate::library::LibraryStore;
    use crate::persistence::InMemoryKeyValueStore;
    use crate::saved_settings::{
        in_memory_settings, MemorySecrets, MemorySettingsFile, SaveOutcome, SavedArrow,
    };
    use crate::store::ArrowStore;
    use crate::Error;

    const HOST: &str = "local";

    fn keeper(saved: SavedSettings) -> LibraryKeeper {
        let library = LibraryStore::new(Arc::new(InMemoryKeyValueStore::new()));
        let tree = TreeFollower::new(ArrowStore::default(), library, HOST);
        LibraryKeeper::new(saved, DownloadStore::default(), tree)
    }

    fn rows(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(ToString::to_string).collect()
    }

    #[tokio::test]
    async fn a_version_that_was_installed_gets_nothing_of_the_one_that_left() {
        let run = |row: &str, id: &str, method: &str| RuntimeUpdate {
            namespace: row.into(),
            last_return: Some(LastReturn {
                execution_id: Some(id.into()),
                method: method.into(),
                ..LastReturn::default()
            }),
            ..RuntimeUpdate::default()
        };
        for (of_new, expected) in [
            (run("a@v1", "2", "_install"), None),
            (run("a@v1", "1", "_install"), Some("a@v1")),
            (run("a@v1", "2", "_update"), Some("a@v1")),
        ] {
            let keeper = keeper(in_memory_settings());
            for update in [run("a@v0", "1", "_install"), of_new.clone()] {
                keeper.downloads.hear(HOST, &update, 0);
            }
            keeper.library_changed(rows(&["a@v0"]));
            keeper.library_changed(rows(&["a@v0", "a@v1"]));
            let next = keeper.departed("a@v0");
            assert_eq!(next.as_deref(), expected, "{of_new:?}");
        }
    }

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
        let save = async |arrow| {
            let saving = saved.start_saving(HOST, arrow);
            saving.save(&token, "one").await
        };
        save("a@v0").await.unwrap();
        let keeper = keeper(saved.clone());
        let (go, wait_go) = mpsc::channel::<()>();
        secrets.before_next_use(move || wait_go.recv().unwrap());
        let follow = async {
            for rows in [rows(&["a@v0"]), rows(&["a@v0", "a@v1"])] {
                keeper.library_changed(rows);
            }
            assert_eq!(keeper.departed("a@v0").as_deref(), Some("a@v1"));
            assert!(!saved.of(HOST, "a@v1").accounts.is_empty());
            keeper.removed_here("a@v1");
            for arrow in ["a@v0", "a@v1"] {
                assert_eq!(saved.of(HOST, arrow), SavedArrow::default());
            }
            go.send(()).unwrap();
        };
        let (written, ()) = tokio::join!(save("b@v0"), follow);
        written.unwrap();
        saved.clean_up_every_host().await.unwrap();
        assert_eq!(secrets.all().len(), 1);
    }

    #[tokio::test]
    async fn an_arrow_that_another_client_removes_takes_nothing_more() {
        let leave: [fn(&LibraryKeeper); 2] = [
            |keeper| drop(keeper.departed("a@v0")),
            |keeper| keeper.library_was_read(BTreeSet::new()),
        ];
        for leave in leave {
            let saved = in_memory_settings();
            let keeper = keeper(saved.clone());
            keeper.library_was_read(rows(&["a@v0"]));
            let saving = saved.start_saving(HOST, "a@v0");
            let first = saving.save(&token(), "one").await;
            assert_eq!(first, Ok(SaveOutcome::Saved));
            leave(&keeper);
            let second = saving.save(&token(), "two").await;
            assert_eq!(second, Err(Error::ArrowGone));
            assert_eq!(saved.of(HOST, "a@v0"), SavedArrow::default());
        }
    }
}
