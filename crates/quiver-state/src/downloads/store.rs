use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::futures::Notified;
use tokio::sync::Notify;

use super::{HostDownloads, OutsideRead, PendingMove, StartUnderWay, UnderWay};
use crate::domain::{DownloadJob, RuntimeUpdate};
use crate::observable::Store;

#[derive(Clone, Default)]
pub struct DownloadStore {
    store: Store<HashMap<String, HostDownloads>>,
    asked_again: Arc<Notify>,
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

    fn change_runs(
        &self,
        host: &str,
        change: impl FnOnce(&mut UnderWay),
    ) {
        self.change(host, |downloads| {
            change(&mut downloads.under_way);
            downloads.follow_runs();
        });
    }

    pub fn show(
        &self,
        host: &str,
        jobs: Vec<DownloadJob>,
    ) {
        self.change(host, |downloads| {
            downloads.jobs = jobs;
            downloads.moving = None;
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
        self.change(host, |downloads| {
            downloads.under_way.hear(update, now_ms);
            downloads.end_accepted_move(&update.namespace);
            downloads.follow_runs();
        });
    }

    pub fn begin_start(
        &self,
        host: &str,
        row: &str,
        start: StartUnderWay,
    ) {
        self.change_runs(host, |runs| runs.begin_start(row, start));
    }

    pub fn end_start(
        &self,
        host: &str,
        row: &str,
    ) {
        self.change_runs(host, |runs| runs.end_start(row));
    }

    pub fn begin_switch(
        &self,
        host: &str,
        to: &str,
    ) {
        self.change_runs(host, |runs| runs.begin_switch(to));
    }

    pub fn end_switch(
        &self,
        host: &str,
        to: &str,
    ) {
        self.change_runs(host, |runs| runs.end_switch(to));
    }

    pub fn forget_runs_of(
        &self,
        host: &str,
        row: &str,
    ) {
        self.change_runs(host, |runs| runs.forget(row));
    }

    pub fn clear_finished(
        &self,
        host: &str,
    ) {
        self.change_runs(host, UnderWay::clear_ended);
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

    pub fn begin_runtimes(
        &self,
        host: &str,
    ) {
        self.change(host, |downloads| downloads.under_way.begin_read());
    }

    pub fn read_ended(
        &self,
        host: &str,
        runtimes: &[RuntimeUpdate],
        now_ms: i64,
    ) {
        self.change_runs(host, |runs| runs.read(runtimes, now_ms));
        self.change(host, |downloads| {
            downloads.is_known = true;
            downloads.has_failed = false;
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

    pub fn begin_move(
        &self,
        host: &str,
        moving: PendingMove,
    ) {
        self.change(host, |downloads| downloads.moving = Some(moving));
    }

    pub fn accept_move(
        &self,
        host: &str,
        accepted: &PendingMove,
    ) {
        self.change(host, |downloads| {
            let moving = downloads.moving.iter_mut();
            let accepted = moving.filter(|moving| *moving == accepted);
            accepted.for_each(|moving| moving.is_accepted = true);
        });
    }

    pub fn end_move(
        &self,
        host: &str,
        ended: &PendingMove,
    ) {
        self.change(host, |downloads| {
            downloads.moving = downloads.moving.take().filter(|moving| moving != ended);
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

    pub(crate) fn note_printed(
        &self,
        host: &str,
        run: &str,
        line: Option<String>,
    ) {
        self.change(host, |downloads| downloads.printed.note(run, line));
    }

    pub(super) fn note_outside(
        &self,
        host: &str,
        arrow: &str,
        read: OutsideRead,
    ) {
        self.change(host, |downloads| downloads.outside.note(arrow, read));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        example_step, ActiveRun, DownloadState, StepDownload, StepProgress, StepStatus,
    };

    const HOST: &str = "local";
    const ROW: &str = "a@stable";

    fn waiting_at(place: u32) -> RuntimeUpdate {
        let step = StepProgress {
            download: Some(StepDownload {
                state: DownloadState::Waiting,
                place,
                received: 0,
                total: None,
            }),
            ..example_step(0, "Downloading", StepStatus::Running)
        };
        RuntimeUpdate {
            namespace: ROW.into(),
            active_run: Some(ActiveRun {
                method: "_install".into(),
                steps: vec![step],
                ..ActiveRun::default()
            }),
            ..RuntimeUpdate::default()
        }
    }

    fn places(store: &DownloadStore) -> Vec<Option<u32>> {
        let jobs = store.of(HOST).jobs;
        jobs.iter().map(|job| job.position).collect()
    }

    #[test]
    fn each_host_has_its_own_jobs() {
        let store = DownloadStore::default();
        store.hear(HOST, &waiting_at(2), 0);
        assert_eq!(places(&store), [Some(2)]);
        assert_eq!(store.of("conn-1"), HostDownloads::default());
    }

    #[test]
    fn a_dropped_card_waits_for_its_place_or_the_refusal() {
        let store = DownloadStore::default();
        let to = |position| PendingMove {
            job_id: ROW.into(),
            position,
            is_accepted: false,
        };
        store.hear(HOST, &waiting_at(2), 0);
        store.begin_move(HOST, to(0));
        store.hear(HOST, &waiting_at(2), 0);
        assert_eq!(store.of(HOST).moving, Some(to(0)));
        store.hear(HOST, &waiting_at(0), 0);
        assert_eq!(store.of(HOST).moving, None);

        store.begin_move(HOST, to(7));
        store.accept_move(HOST, &to(7));
        store.hear(HOST, &waiting_at(4), 0);
        assert_eq!(store.of(HOST).moving, None);

        store.begin_move(HOST, to(1));
        store.end_move(HOST, &to(3));
        assert_eq!(store.of(HOST).moving, Some(to(1)));
        store.end_move(HOST, &to(1));
        assert_eq!(store.of(HOST).moving, None);
    }

    #[test]
    fn a_card_that_is_no_longer_there_is_not_moving() {
        let store = DownloadStore::default();
        store.hear(HOST, &waiting_at(2), 0);
        let moving = PendingMove {
            job_id: ROW.into(),
            position: 0,
            is_accepted: false,
        };
        store.begin_move(HOST, moving);
        store.forget_runs_of(HOST, ROW);
        assert_eq!(store.of(HOST).moving, None);
    }
}
