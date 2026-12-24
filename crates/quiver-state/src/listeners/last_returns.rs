use std::collections::HashMap;
use std::sync::Arc;

use tokio::task::JoinHandle;

use crate::core_api::CoreApi;
use crate::domain::{ArrowEntry, DownloadJob, LastReturn};
use crate::downloads::DownloadStore;
use crate::queries::arrow::fetch_last_return;
use crate::store::ArrowStore;
use crate::{Error, Result};

type Seen = (DownloadJob, Option<ArrowEntry>);
type Asked = HashMap<String, Option<Seen>>;

pub(super) struct LastReturns {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) arrows: ArrowStore,
    pub(super) downloads: DownloadStore,
    pub(super) connection_id: String,
}

fn is_an_answer(answer: &Result<Option<LastReturn>>) -> bool {
    answer.as_ref().err().is_none_or(Error::is_not_found)
}

impl LastReturns {
    fn seen_of(
        &self,
        job: &DownloadJob,
    ) -> Seen {
        let row = self.arrows.entry(&self.arrow_of(job));
        (job.clone(), row)
    }

    fn to_ask(
        &self,
        asked: &Asked,
    ) -> Vec<DownloadJob> {
        let downloads = self.downloads.of(&self.connection_id);
        let jobs = downloads.queue.jobs.iter();
        jobs.filter(|job| job.has_failed_step() && downloads.was_the_last_to_run(job))
            .filter(|job| match asked.get(&job.id) {
                Some(None) => false,
                Some(Some(seen)) => *seen != self.seen_of(job),
                None => true,
            })
            .cloned()
            .collect()
    }

    fn arrow_of(
        &self,
        job: &DownloadJob,
    ) -> String {
        let names = [Some(&job.namespace), job.switch_to.as_ref()];
        let mut names = names.into_iter().flatten();
        let row = names.find(|name| self.arrows.entry(name).is_some());
        row.unwrap_or(&job.namespace).clone()
    }

    async fn ask(
        &self,
        job: &DownloadJob,
    ) -> Result<Option<LastReturn>> {
        let pinned = self.api.pin().await;
        if pinned.host != self.connection_id {
            return Err(Error::HostChanged);
        }
        fetch_last_return(pinned.api.as_ref(), &self.arrow_of(job)).await
    }

    fn keep(
        &self,
        job: &DownloadJob,
        answer: &Result<Option<LastReturn>>,
    ) {
        match answer {
            Ok(Some(last)) => {
                let host = &self.connection_id;
                self.downloads.add_last_return(host, &job.id, last.clone());
            }
            Ok(None) => {}
            Err(err) => log::warn!(
                "{}: its last run could not be read: {}",
                job.namespace,
                err.without_what_core_said()
            ),
        }
    }

    async fn ask_for_all(
        &self,
        asked: &mut Asked,
    ) {
        for job in self.to_ask(asked) {
            let seen = self.seen_of(&job);
            let answer = self.ask(&job).await;
            self.keep(&job, &answer);
            asked.insert(job.id, (!is_an_answer(&answer)).then_some(seen));
        }
    }

    async fn follow(self) {
        let mut asked = Asked::new();
        let mut jobs = self.downloads.store().subscribe();
        let mut rows = self.arrows.store().subscribe();
        loop {
            self.ask_for_all(&mut asked).await;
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
    use serde_json::{json, Value};

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::{
        ArrowState, DownloadFailure, DownloadQueue, DownloadStage, RuntimeUpdate,
        LOCAL_CONNECTION_ID,
    };
    use crate::downloads::{downloads_page, FinishedResult};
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
                message: "what Core says".into(),
                detail: None,
            }),
            ..DownloadJob::default()
        }
    }

    fn opened(
        api: &FakeCoreApi,
        jobs: Vec<DownloadJob>,
    ) -> (DownloadStore, ArrowStore, JoinHandle<()>) {
        let (downloads, arrows) = (DownloadStore::default(), ArrowStore::default());
        let task = LastReturns {
            api: Arc::new(api.clone()),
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
        (downloads, arrows, task)
    }

    fn detail() -> Value {
        json!({
            "namespace": GAME, "name": "Game", "description": "", "state": "absent",
            "last_return": {
                "method": "_install", "outcome": "failed",
                "steps": [{
                    "index": 0, "title": "Unpacking", "status": "failed", "type": "run",
                    "error": "exit status 1", "output": "No space left on device\n"
                }]
            }
        })
    }

    async fn until_one_is_read(downloads: &DownloadStore) {
        let mut changes = downloads.store().subscribe();
        while downloads.of(LOCAL_CONNECTION_ID).last_returns.is_empty() {
            changes.changed().await.unwrap();
        }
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
        api.route(Method::Get, GAME_DETAIL, detail());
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
        let (downloads, _arrows, _task) = opened(&api, jobs);
        until_one_is_read(&downloads).await;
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

    fn listed(namespace: &str) -> ArrowCatalogRecord {
        ArrowCatalogRecord {
            namespace: namespace.into(),
            ..ArrowCatalogRecord::default()
        }
    }

    #[tokio::test]
    async fn one_that_could_not_be_read_waits_for_a_change_of_its_own_job_or_row() {
        type Change = fn(&DownloadStore, &ArrowStore);
        let its_row: Change = |_, arrows| {
            arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state: ArrowState::Ready,
                ..RuntimeUpdate::default()
            });
        };
        let its_job: Change = |downloads, _| {
            let mut queue = downloads.of(LOCAL_CONNECTION_ID).queue;
            queue.jobs[0].target_ref = "v2".into();
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        };
        for change in [its_row, its_job] {
            let api = FakeCoreApi::new();
            api.route_error(Method::Get, GAME_DETAIL, 500, "not now");
            let (downloads, arrows, _task) = opened(&api, vec![failed(GAME, "step_failed")]);
            api.wait_call(Method::Get, GAME_DETAIL).await;
            arrows.set_catalog(&[listed(GAME), listed(TOOL)]);
            let mut queue = downloads.of(LOCAL_CONNECTION_ID).queue;
            queue.jobs.push(failed(TOOL, "step_failed"));
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
            api.wait_call(Method::Get, TOOL_DETAIL).await;
            assert_eq!(api.calls_to(Method::Get, GAME_DETAIL), 2);
            api.route(Method::Get, GAME_DETAIL, detail());
            change(&downloads, &arrows);
            until_one_is_read(&downloads).await;
            assert_eq!(
                reasons(&downloads),
                ["No space left on device", "what Core says"]
            );
        }
    }
}
