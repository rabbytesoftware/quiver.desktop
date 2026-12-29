use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use tokio::sync::futures::Notified;
use tokio::sync::Notify;

use super::{HostDownloads, OutsideRead, PendingMove};
use crate::domain::{
    DownloadJob, DownloadProgress, DownloadQueue, DownloadStage, LastReturn, RuntimeUpdate,
};
use crate::observable::Store;

#[derive(Clone, Default)]
pub struct DownloadStore {
    store: Store<HashMap<String, HostDownloads>>,
    asked_again: Arc<Notify>,
}

fn refreshed(
    progress: DownloadProgress,
    job: &DownloadJob,
) -> DownloadProgress {
    DownloadProgress {
        received: job.received,
        total: job.total,
        ..progress
    }
}

fn progress_after(
    queue: &DownloadQueue,
    progress: DownloadProgress,
) -> Option<DownloadProgress> {
    let job = queue
        .jobs
        .iter()
        .find(|job| job.stage == DownloadStage::Downloading && job.id == progress.job_id)?;
    Some(refreshed(progress, job))
}

impl DownloadStore {
    pub fn store(&self) -> &Store<HashMap<String, HostDownloads>> {
        &self.store
    }

    pub fn of(
        &self,
        host: &str,
    ) -> HostDownloads {
        self.store
            .read(|hosts| hosts.get(host).cloned().unwrap_or_default())
    }

    pub fn arrow_share(
        &self,
        host: &str,
        namespace: &str,
    ) -> Option<f32> {
        self.store
            .read(|hosts| hosts.get(host)?.arrow_share(namespace))
    }

    pub fn read<T>(
        &self,
        host: &str,
        read: impl FnOnce(&HostDownloads) -> T,
    ) -> T {
        self.store.read(|hosts| match hosts.get(host) {
            Some(downloads) => read(downloads),
            None => read(&HostDownloads::default()),
        })
    }

    fn change(
        &self,
        host: &str,
        change: impl FnOnce(&mut HostDownloads),
    ) {
        self.store
            .update(|hosts| change(hosts.entry(host.to_string()).or_default()));
    }

    pub fn set_queue(
        &self,
        host: &str,
        queue: DownloadQueue,
    ) {
        self.change(host, |downloads| {
            let progress = downloads.progress.take();
            downloads.progress = progress.and_then(|progress| progress_after(&queue, progress));
            downloads.moving = None;
            downloads
                .last_returns
                .retain(|id, _| queue.jobs.iter().any(|job| job.id == *id));
            downloads.heard.hear(&queue.jobs);
            downloads.queue = queue;
            downloads.is_known = true;
            downloads.has_failed = false;
        });
    }

    pub fn hear(
        &self,
        host: &str,
        update: &RuntimeUpdate,
        now_ms: i64,
    ) {
        self.change(host, |downloads| downloads.under_way.hear(update, now_ms));
    }

    pub fn begin_runtimes(
        &self,
        host: &str,
    ) {
        self.change(host, |downloads| downloads.under_way.begin_read());
    }

    pub fn read_runtimes(
        &self,
        host: &str,
        runtimes: &[RuntimeUpdate],
        now_ms: i64,
    ) {
        self.change(host, |downloads| {
            downloads.under_way.read(runtimes, now_ms);
        });
    }

    pub fn forget_runs_of(
        &self,
        host: &str,
        row: &str,
    ) {
        self.change(host, |downloads| downloads.under_way.forget(row));
    }

    pub fn read_began(
        &self,
        host: &str,
    ) {
        self.change(host, |downloads| {
            downloads.has_failed = false;
            downloads.outside.forget_unanswered();
        });
    }

    pub fn read_failed(
        &self,
        host: &str,
    ) {
        self.change(host, |downloads| downloads.has_failed = true);
    }

    pub fn try_again(
        &self,
        host: &str,
    ) {
        self.read_began(host);
        self.asked_again.notify_waiters();
    }

    pub(crate) fn asked_again(&self) -> Notified<'_> {
        self.asked_again.notified()
    }

    pub fn set_progress(
        &self,
        host: &str,
        progress: DownloadProgress,
    ) {
        self.change(host, |downloads| downloads.progress = Some(progress));
    }

    pub fn begin_move(
        &self,
        host: &str,
        moving: PendingMove,
    ) {
        self.change(host, |downloads| downloads.moving = Some(moving));
    }

    pub fn refuse_move(
        &self,
        host: &str,
        refused: &PendingMove,
    ) {
        self.change(host, |downloads| {
            downloads.moving = downloads.moving.take().filter(|moving| moving != refused);
        });
    }

    pub fn add_last_returns(
        &self,
        host: &str,
        job_id: &str,
        runs: BTreeMap<String, LastReturn>,
    ) {
        self.change(host, |downloads| {
            let kept = downloads.last_returns.entry(job_id.to_string());
            kept.or_default().extend(runs);
        });
    }

    pub fn begin_outside(
        &self,
        host: &str,
        arrows: &[String],
    ) {
        self.change(host, |downloads| {
            for arrow in arrows {
                downloads.outside.note(arrow, OutsideRead::UnderWay);
            }
        });
    }

    pub(super) fn note_outside(
        &self,
        host: &str,
        arrow: &str,
        read: OutsideRead,
    ) {
        self.change(host, |downloads| downloads.outside.note(arrow, read));
    }

    pub fn close_failure(
        &self,
        host: &str,
        job_id: &str,
    ) {
        self.change(host, |downloads| {
            downloads.closed_failures.insert(job_id.to_string());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::downloads::HeardJobs;

    const HOST: &str = "local";

    fn queue(received: u64) -> DownloadQueue {
        DownloadQueue {
            paused: false,
            jobs: vec![DownloadJob {
                id: "1".into(),
                stage: DownloadStage::Downloading,
                position: Some(0),
                received,
                total: Some(100),
                ..DownloadJob::default()
            }],
        }
    }

    fn progress(received: u64) -> DownloadProgress {
        DownloadProgress {
            job_id: "1".into(),
            received,
            total: Some(100),
            rate: 7,
            eta_seconds: Some(3),
        }
    }

    #[test]
    fn each_host_keeps_its_own_queue() {
        let store = DownloadStore::default();
        store.set_queue(HOST, queue(1));
        let mut heard = HeardJobs::default();
        heard.hear(&queue(1).jobs);
        assert_eq!(
            store.of(HOST),
            HostDownloads {
                is_known: true,
                queue: queue(1),
                heard,
                ..HostDownloads::default()
            }
        );
        assert_eq!(store.of("conn-1"), HostDownloads::default());
    }

    #[test]
    fn the_newest_message_says_how_much_there_is() {
        let store = DownloadStore::default();
        store.set_queue(HOST, queue(1));
        store.set_progress(HOST, progress(40));
        assert_eq!(store.of(HOST).progress, Some(progress(40)));
        store.set_queue(HOST, queue(10));
        assert_eq!(store.of(HOST).progress, Some(progress(10)));
        store.set_queue(HOST, DownloadQueue::default());
        assert_eq!(store.of(HOST).progress, None);
    }

    #[test]
    fn a_run_that_was_kept_stays_when_a_later_read_finds_only_another() {
        let store = DownloadStore::default();
        let runs = |row: &str| BTreeMap::from([(row.to_string(), LastReturn::default())]);
        for row in ["java", "node"] {
            store.add_last_returns(HOST, "1", runs(row));
        }
        let kept = &store.of(HOST).last_returns["1"];
        let rows: Vec<&str> = kept.keys().map(String::as_str).collect();
        assert_eq!(rows, ["java", "node"]);
    }

    #[test]
    fn a_dropped_card_waits_for_the_next_queue_or_the_refusal() {
        let store = DownloadStore::default();
        let to = |position| PendingMove {
            job_id: "2".into(),
            position,
        };
        store.begin_move(HOST, to(0));
        assert_eq!(store.of(HOST).moving, Some(to(0)));
        store.refuse_move(HOST, &to(0));
        assert_eq!(store.of(HOST).moving, None);

        store.begin_move(HOST, to(1));
        store.refuse_move(HOST, &to(0));
        assert_eq!(store.of(HOST).moving, Some(to(1)));
        store.set_queue(HOST, queue(1));
        assert_eq!(store.of(HOST).moving, None);
    }

    #[test]
    fn a_failure_is_told_though_the_clock_of_core_went_back() {
        let store = DownloadStore::default();
        let failed = |id: &str, queued_at: &str| DownloadJob {
            id: id.into(),
            namespace: "a@stable".into(),
            stage: DownloadStage::Failed,
            queued_at: queued_at.into(),
            ..DownloadJob::default()
        };
        let first = failed("1", "2026-12-24T10:00:00Z");
        let second = failed("2", "2026-12-24T09:00:00Z");
        for jobs in [vec![first.clone()], vec![first, second.clone()]] {
            store.set_queue(
                HOST,
                DownloadQueue {
                    paused: false,
                    jobs,
                },
            );
        }
        assert_eq!(store.of(HOST).failed_job("a@stable"), Some(&second));
    }
}
