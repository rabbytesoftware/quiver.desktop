use std::collections::HashSet;
use std::sync::Arc;

use tokio::task::JoinHandle;

use crate::core_api::CoreApi;
use crate::domain::{ArrowEntry, DownloadJob, LastReturn};
use crate::downloads::DownloadStore;
use crate::queries::arrow::fetch_last_return;
use crate::store::ArrowStore;
use crate::{Error, Result};

pub(super) struct LastReturns {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) arrows: ArrowStore,
    pub(super) downloads: DownloadStore,
    pub(super) connection_id: String,
}

impl LastReturns {
    fn row_of(
        &self,
        job: &DownloadJob,
    ) -> Option<ArrowEntry> {
        let row = self.arrows.entry(&job.namespace);
        row.or_else(|| self.arrows.entry(job.switch_to.as_deref()?))
    }

    fn missing(
        &self,
        asked: &HashSet<String>,
    ) -> Option<DownloadJob> {
        let downloads = self.downloads.of(&self.connection_id);
        let is_missing = |job: &&DownloadJob| {
            let row = self.row_of(job);
            downloads.last_return_of(job, row.as_ref()).is_none()
        };
        let jobs = downloads.queue.jobs.iter();
        jobs.filter(|job| job.has_failed_step() && !asked.contains(&job.id))
            .filter(|job| downloads.was_the_last_to_run(job))
            .find(is_missing)
            .cloned()
    }

    async fn read(
        &self,
        job: &DownloadJob,
    ) -> Result<Option<LastReturn>> {
        let pinned = self.api.pin().await;
        if pinned.host != self.connection_id {
            return Err(Error::HostChanged);
        }
        let row = self.row_of(job).map(|row| row.namespace);
        let namespace = row.unwrap_or_else(|| job.namespace.clone());
        fetch_last_return(pinned.api.as_ref(), &namespace).await
    }

    async fn add(
        &self,
        job: &DownloadJob,
    ) {
        let host = &self.connection_id;
        match self.read(job).await {
            Ok(Some(last)) => self.downloads.add_last_return(host, &job.id, last),
            Ok(None) => {}
            Err(err) => log::warn!("{}: its last run could not be read: {err}", job.namespace),
        }
    }

    async fn follow(self) {
        let mut asked = HashSet::new();
        let mut jobs = self.downloads.store().subscribe();
        loop {
            while let Some(job) = self.missing(&asked) {
                self.add(&job).await;
                asked.insert(job.id);
            }
            if jobs.changed().await.is_err() {
                return;
            }
        }
    }

    pub(super) fn open(self) -> JoinHandle<()> {
        tokio::spawn(self.follow())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::{DownloadFailure, DownloadQueue, DownloadStage, LOCAL_CONNECTION_ID};
    use crate::downloads::{downloads_page, FinishedResult};

    const GAME: &str = "github.com/acme/game@stable";
    const GAME_DETAIL: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
    const TOOL: &str = "github.com/acme/tool@stable";
    const TOOL_DETAIL: &str = "/v0/arrow/github.com%2Facme%2Ftool%40stable";

    fn failed(
        namespace: &str,
        code: &str,
    ) -> DownloadJob {
        DownloadJob {
            id: namespace.into(),
            namespace: namespace.into(),
            stage: DownloadStage::Failed,
            failure: Some(DownloadFailure {
                code: code.into(),
                message: "what Core says".into(),
                detail: None,
            }),
            ..DownloadJob::default()
        }
    }

    fn opened(
        api: &FakeCoreApi,
        jobs: Vec<DownloadJob>,
    ) -> (DownloadStore, JoinHandle<()>) {
        let downloads = DownloadStore::default();
        let task = LastReturns {
            api: Arc::new(api.clone()),
            arrows: ArrowStore::default(),
            downloads: downloads.clone(),
            connection_id: LOCAL_CONNECTION_ID.into(),
        }
        .open();
        let queue = DownloadQueue {
            paused: false,
            jobs,
        };
        downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        (downloads, task)
    }

    fn reasons(downloads: &DownloadStore) -> Vec<String> {
        let page = downloads_page(&downloads.of(LOCAL_CONNECTION_ID), |_| None);
        let words = page
            .finished
            .into_iter()
            .map(|finished| match finished.result {
                FinishedResult::Failed { message } => message,
                other => format!("{other:?}"),
            });
        words.collect()
    }

    #[tokio::test]
    async fn a_run_that_failed_is_read_for_its_job_also_without_a_row() {
        let api = FakeCoreApi::new();
        let detail = json!({
            "namespace": GAME, "name": "Game", "description": "", "state": "absent",
            "last_return": {
                "method": "_install", "outcome": "failed",
                "steps": [{
                    "index": 0, "title": "Unpacking", "status": "failed", "type": "run",
                    "error": "exit status 1", "output": "No space left on device\n"
                }]
            }
        });
        api.route(Method::Get, GAME_DETAIL, detail);
        let earlier = DownloadJob {
            id: "earlier".into(),
            finished_at: Some("2026-12-23T10:00:00Z".into()),
            ..failed(GAME, "step_failed")
        };
        let latest = DownloadJob {
            finished_at: Some("2026-12-23T11:00:00Z".into()),
            ..failed(GAME, "step_failed")
        };
        let jobs = vec![failed(TOOL, "checksum_mismatch"), earlier, latest];
        let (downloads, _task) = opened(&api, jobs);
        let mut changes = downloads.store().subscribe();
        while downloads.of(LOCAL_CONNECTION_ID).last_returns.is_empty() {
            changes.changed().await.unwrap();
        }
        assert_eq!(
            reasons(&downloads),
            [
                "what Core says",
                "what Core says",
                "No space left on device"
            ]
        );
        assert_eq!(api.calls_to(Method::Get, GAME_DETAIL), 1);
        assert_eq!(api.calls_to(Method::Get, TOOL_DETAIL), 0);
        downloads.set_queue(LOCAL_CONNECTION_ID, DownloadQueue::default());
        assert_eq!(downloads.of(LOCAL_CONNECTION_ID).last_returns.len(), 0);
    }

    #[tokio::test]
    async fn an_arrow_that_cannot_be_read_does_not_hold_up_the_next_one() {
        let api = FakeCoreApi::new();
        api.route_error(Method::Get, GAME_DETAIL, 500, "not now");
        let jobs = vec![failed(GAME, "step_failed"), failed(TOOL, "step_failed")];
        let (_downloads, _task) = opened(&api, jobs);
        api.wait_call(Method::Get, TOOL_DETAIL).await;
        assert_eq!(api.calls_to(Method::Get, GAME_DETAIL), 1);
    }
}
