use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::watch;

use super::seen::Seen;
use super::tree_follower::TreeFollower;
use crate::domain::{DownloadJob, DownloadQueue};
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
        if switching(&self.jobs()).contains(arrow) {
            seen.half_done.insert(arrow.into());
            return;
        }
        self.finish(self.saved.forget(&self.host, arrow));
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
        if !seen.is_decided {
            return self.tree.follow(LibraryRead::WithoutQueue);
        }
        let jobs = self.jobs();
        self.tree.follow(LibraryRead::Live(&jobs));
        report(self.saved.count_switches(&self.host, &jobs));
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

    pub(super) fn queue_was_read(
        &self,
        queue: DownloadQueue,
    ) {
        self.know_queue(self.seen(), queue);
    }

    pub(super) fn queue_was_answered(
        &self,
        connection: u64,
        queue: DownloadQueue,
    ) {
        let seen = self.seen();
        if !seen.has_queue && connection == self.connection() {
            self.know_queue(seen, queue);
        }
    }

    fn know_queue(
        &self,
        mut seen: MutexGuard<'_, Seen>,
        queue: DownloadQueue,
    ) {
        let going_on = switching(&queue.jobs);
        self.downloads.set_queue(&self.host, queue);
        seen.has_queue = true;
        if seen.library.is_some() || seen.half_done.is_subset(&going_on) {
            return self.catch_up(&mut seen);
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
        let has_queue = seen.has_queue;
        let Some(library) = seen.library.take_if(|_| has_queue) else {
            return self.follow(seen);
        };
        let jobs = self.jobs();
        self.tree.follow(LibraryRead::Complete(&jobs));
        self.finish(self.saved.keep_library(&self.host, &library, &jobs));
        seen.is_decided = true;
        seen.half_done = &switching(&jobs) - &library;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;
    use crate::domain::{ArrowVariable, VariableType};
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

    fn queue(id: &str) -> DownloadQueue {
        DownloadQueue {
            jobs: vec![DownloadJob {
                id: id.into(),
                ..DownloadJob::default()
            }],
            ..DownloadQueue::default()
        }
    }

    #[test]
    fn an_answer_counts_only_for_its_connection_and_until_the_stream_speaks() {
        let keeper = keeper(in_memory_settings());
        let lost = keeper.connection();
        keeper.library_is_unknown();
        let now = keeper.connection();
        let shown = || keeper.downloads.of(HOST).queue;
        keeper.queue_was_answered(lost, queue("lost"));
        assert_eq!(shown(), DownloadQueue::default());
        keeper.queue_was_answered(now, queue("answer"));
        assert_eq!(shown(), queue("answer"));
        keeper.queue_was_read(queue("stream"));
        keeper.queue_was_answered(now, queue("late"));
        assert_eq!(shown(), queue("stream"));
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
            keeper.replaced("a@v0", "a@v1");
            assert!(!saved.of(HOST, "a@v1").accounts.is_empty());
            keeper.removed("a@v1");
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
            |keeper| keeper.removed("a@v0"),
            |keeper| keeper.library_was_read(BTreeSet::new()),
        ];
        for leave in leave {
            let saved = in_memory_settings();
            let keeper = keeper(saved.clone());
            keeper.queue_was_read(DownloadQueue::default());
            keeper.library_was_read(["a@v0".to_string()].into());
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
