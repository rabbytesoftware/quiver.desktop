use std::collections::HashSet;
use std::sync::Arc;

use tokio::task::JoinHandle;

use crate::core_api::CoreApi;
use crate::domain::{ArrowEntry, DownloadJob, LastReturn};
use crate::downloads::DownloadStore;
use crate::queries::arrow::fetch_last_return;
use crate::queries::Host;
use crate::store::ArrowStore;
use crate::{Error, Result};

pub(super) struct LastReturns {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) host: Host,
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
    ) -> Option<String> {
        let jobs = self.downloads.of(&self.connection_id).queue.jobs;
        jobs.iter()
            .filter(|job| job.has_failed_step())
            .filter_map(|job| self.row_of(job))
            .filter(|row| row.last_return.is_none())
            .map(|row| row.namespace)
            .find(|namespace| !asked.contains(namespace))
    }

    async fn read(
        &self,
        namespace: &str,
    ) -> Result<Option<LastReturn>> {
        let pinned = self.api.pin().await;
        if pinned.host != self.connection_id {
            return Err(Error::HostChanged);
        }
        let last = fetch_last_return(pinned.api.as_ref(), namespace).await?;
        if self.host.id() != self.connection_id {
            return Err(Error::HostChanged);
        }
        Ok(last)
    }

    async fn add(
        &self,
        namespace: &str,
    ) {
        match self.read(namespace).await {
            Ok(Some(last)) => self.arrows.add_last_return(namespace, last),
            Ok(None) => {}
            Err(err) => log::warn!("{namespace}: its last run could not be read: {err}"),
        }
    }

    async fn follow(self) {
        let mut asked = HashSet::new();
        let mut jobs = self.downloads.store().subscribe();
        let mut rows = self.arrows.store().subscribe();
        loop {
            while let Some(namespace) = self.missing(&asked) {
                self.add(&namespace).await;
                asked.insert(namespace);
            }
            let changed = tokio::select! {
                changed = jobs.changed() => changed,
                changed = rows.changed() => changed,
            };
            if changed.is_err() {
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
    use crate::arrow_details::run_failure::reason_of;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::{DownloadFailure, DownloadQueue, DownloadStage, LOCAL_CONNECTION_ID};
    use crate::persistence::ArrowCatalogRecord;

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
                ..DownloadFailure::default()
            }),
            ..DownloadJob::default()
        }
    }

    fn opened(
        api: &FakeCoreApi,
        jobs: Vec<DownloadJob>,
    ) -> (ArrowStore, DownloadStore, JoinHandle<()>) {
        let core: Arc<dyn CoreApi> = Arc::new(api.clone());
        let (arrows, downloads) = (ArrowStore::default(), DownloadStore::default());
        let task = LastReturns {
            host: Host::new(core.clone(), Arc::default()),
            api: core,
            arrows: arrows.clone(),
            downloads: downloads.clone(),
            connection_id: LOCAL_CONNECTION_ID.into(),
        }
        .open();
        let queue = DownloadQueue {
            paused: false,
            jobs,
        };
        downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        arrows.set_catalog(&[GAME, TOOL].map(|namespace| ArrowCatalogRecord {
            namespace: namespace.into(),
            ..ArrowCatalogRecord::default()
        }));
        (arrows, downloads, task)
    }

    #[tokio::test]
    async fn a_run_that_failed_before_quiver_started_is_read_for_its_job_alone() {
        let api = FakeCoreApi::new();
        let detail = json!({
            "namespace": GAME, "name": "Game", "description": "", "state": "ready",
            "last_return": {
                "method": "_install", "outcome": "failed",
                "steps": [{
                    "index": 0, "title": "Unpacking", "status": "failed", "type": "run",
                    "error": "exit status 1", "output": "No space left on device\n"
                }]
            }
        });
        api.route(Method::Get, GAME_DETAIL, detail);
        let jobs = vec![
            failed(TOOL, "checksum_mismatch"),
            failed(GAME, "step_failed"),
        ];
        let (arrows, _downloads, _task) = opened(&api, jobs);
        let reason = || arrows.entry(GAME)?.last_return.as_ref().and_then(reason_of);
        let mut changes = arrows.store().subscribe();
        while reason().is_none() {
            changes.changed().await.unwrap();
        }
        assert_eq!(reason().as_deref(), Some("No space left on device"));
        assert_eq!(api.calls_to(Method::Get, TOOL_DETAIL), 0);
    }

    #[tokio::test]
    async fn an_arrow_that_cannot_be_read_does_not_hold_up_the_next_one() {
        let api = FakeCoreApi::new();
        api.route_error(Method::Get, GAME_DETAIL, 500, "not now");
        let jobs = vec![failed(GAME, "step_failed"), failed(TOOL, "step_failed")];
        let (_arrows, _downloads, _task) = opened(&api, jobs);
        api.wait_call(Method::Get, TOOL_DETAIL).await;
        assert_eq!(api.calls_to(Method::Get, GAME_DETAIL), 1);
    }
}
