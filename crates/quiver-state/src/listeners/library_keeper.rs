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
        if switching(&self.jobs()).contains(arrow) {
            seen.half_done.insert(arrow.into());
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
    use super::*;
    use crate::library::LibraryStore;
    use crate::persistence::InMemoryKeyValueStore;
    use crate::saved_settings::in_memory_settings;
    use crate::store::ArrowStore;

    const HOST: &str = "local";

    fn keeper() -> LibraryKeeper {
        let library = LibraryStore::new(Arc::new(InMemoryKeyValueStore::new()));
        let tree = TreeFollower::new(ArrowStore::default(), library, HOST);
        LibraryKeeper::new(in_memory_settings(), DownloadStore::default(), tree)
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
        let keeper = keeper();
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
}
