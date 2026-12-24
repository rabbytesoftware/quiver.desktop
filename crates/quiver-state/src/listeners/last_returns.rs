use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use tokio::task::JoinHandle;

use super::library_keeper::LibraryKeeper;
use crate::core_api::CoreApi;
use crate::domain::{ArrowEntry, DownloadJob, LastReturn};
use crate::downloads::DownloadStore;
use crate::queries::arrow::fetch_last_return;
use crate::store::ArrowStore;
use crate::{Error, Result};

type Seen = (u64, DownloadJob, Vec<ArrowEntry>);
type Runs = BTreeMap<String, LastReturn>;
type Asked = HashMap<String, Option<Seen>>;

pub(super) struct LastReturns {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) arrows: ArrowStore,
    pub(super) downloads: DownloadStore,
    pub(super) keeper: LibraryKeeper,
}

async fn last_return_at(
    api: &dyn CoreApi,
    row: &str,
) -> Result<Option<LastReturn>> {
    match fetch_last_return(api, row).await {
        Err(err) if err.is_not_found() => Ok(None),
        answer => answer,
    }
}

impl LastReturns {
    fn seen_of(
        &self,
        job: &DownloadJob,
    ) -> Seen {
        let rows = job.rows_with_its_run().into_iter();
        let rows = rows.filter_map(|row| self.arrows.entry(row));
        (self.keeper.connection(), job.clone(), rows.collect())
    }

    fn to_ask(
        &self,
        asked: &Asked,
    ) -> Vec<DownloadJob> {
        let downloads = self.downloads.of(self.keeper.host());
        let jobs = downloads.queue.jobs.iter();
        jobs.filter(|job| !job.rows_with_its_run().is_empty())
            .filter(|job| !job.has_failed_step() || downloads.was_the_last_to_run(job))
            .filter(|job| match asked.get(&job.id) {
                Some(None) => false,
                Some(Some(seen)) => *seen != self.seen_of(job),
                None => true,
            })
            .cloned()
            .collect()
    }

    async fn ask(
        &self,
        job: &DownloadJob,
    ) -> Result<Runs> {
        let pinned = self.api.pin().await;
        if pinned.host != self.keeper.host() {
            return Err(Error::HostChanged);
        }
        let mut runs = Runs::new();
        for row in job.rows_with_its_run() {
            let last = last_return_at(pinned.api.as_ref(), row).await?;
            let Some(last) = last.filter(|last| last.is_of(&job.id)) else {
                continue;
            };
            runs.insert(row.into(), last);
            if job.has_failed_step() {
                break;
            }
        }
        Ok(runs)
    }

    fn keep(
        &self,
        job: &DownloadJob,
        answer: &Result<Runs>,
    ) {
        match answer {
            Ok(runs) if runs.is_empty() => {}
            Ok(runs) => {
                let host = self.keeper.host();
                self.downloads.add_last_returns(host, &job.id, runs.clone());
            }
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
            asked.insert(job.id, answer.is_err().then_some(seen));
        }
    }

    async fn follow(self) {
        let mut asked = Asked::new();
        let mut jobs = self.downloads.store().subscribe();
        let mut rows = self.arrows.store().subscribe();
        loop {
            let connection = self.keeper.connection();
            self.ask_for_all(&mut asked).await;
            let changed = tokio::select! {
                changed = jobs.changed() => changed,
                changed = rows.changed() => changed,
                () = self.keeper.wait_for_a_connection_after(connection) => Ok(()),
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
        ArrowState, DownloadFailure, DownloadQueue, DownloadStage, DownloadVerb, RuntimeUpdate,
        LOCAL_CONNECTION_ID,
    };
    use crate::downloads::{downloads_page, FinishedResult};
    use crate::i18n::Translator;
    use crate::library::LibraryStore;
    use crate::listeners::tree_follower::TreeFollower;
    use crate::persistence::{ArrowCatalogRecord, InMemoryKeyValueStore};
    use crate::saved_settings::in_memory_settings;

    const GAME: &str = "github.com/acme/game@stable";
    const GAME_DETAIL: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
    const TOOL: &str = "github.com/acme/tool@stable";
    const TOOL_DETAIL: &str = "/v0/arrow/github.com%2Facme%2Ftool%40stable";

    const LAST: &str = "github.com/acme/last@stable";
    const LAST_DETAIL: &str = "/v0/arrow/github.com%2Facme%2Flast%40stable";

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

    struct Opened {
        downloads: DownloadStore,
        arrows: ArrowStore,
        keeper: LibraryKeeper,
        _task: JoinHandle<()>,
    }

    fn opened(
        api: &FakeCoreApi,
        jobs: Vec<DownloadJob>,
    ) -> Opened {
        let (downloads, arrows) = (DownloadStore::default(), ArrowStore::default());
        let library = LibraryStore::new(Arc::new(InMemoryKeyValueStore::new()));
        let tree = TreeFollower::new(arrows.clone(), library, LOCAL_CONNECTION_ID);
        let keeper = LibraryKeeper::new(in_memory_settings(), downloads.clone(), tree);
        let task = LastReturns {
            api: Arc::new(api.clone()),
            arrows: arrows.clone(),
            downloads: downloads.clone(),
            keeper: keeper.clone(),
        }
        .open();
        let queue = DownloadQueue {
            paused: false,
            jobs,
        };
        downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        Opened {
            downloads,
            arrows,
            keeper,
            _task: task,
        }
    }

    fn detail() -> Value {
        json!({
            "namespace": GAME, "name": "Game", "description": "", "state": "absent",
            "last_return": {
                "job_id": GAME,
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
                FinishedResult::Failed(reason) => reason.text(&Translator::default()),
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
        let opened = opened(&api, jobs);
        let downloads = &opened.downloads;
        until_one_is_read(downloads).await;
        assert_eq!(
            reasons(downloads),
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
    async fn the_run_of_a_job_stays_when_the_arrow_names_another_one_later() {
        let api = FakeCoreApi::new();
        api.route(Method::Get, GAME_DETAIL, detail());
        let opened = opened(&api, vec![failed(GAME, "step_failed")]);
        until_one_is_read(&opened.downloads).await;
        for job_id in [json!("another"), Value::Null] {
            let mut later = detail();
            later["last_return"]["job_id"] = job_id;
            let api = FakeCoreApi::new();
            api.route(Method::Get, GAME_DETAIL, later);
            let _again = LastReturns {
                api: Arc::new(api.clone()),
                arrows: opened.arrows.clone(),
                downloads: opened.downloads.clone(),
                keeper: opened.keeper.clone(),
            }
            .open();
            let mut queue = opened.downloads.of(LOCAL_CONNECTION_ID).queue;
            queue.jobs.truncate(1);
            queue.jobs.push(failed(TOOL, "step_failed"));
            opened.downloads.set_queue(LOCAL_CONNECTION_ID, queue);
            api.wait_call(Method::Get, TOOL_DETAIL).await;
            assert_eq!(api.calls_to(Method::Get, GAME_DETAIL), 1);
            assert_eq!(
                reasons(&opened.downloads),
                ["No space left on device", "what Core says"]
            );
        }
    }

    #[tokio::test]
    async fn a_failed_switch_takes_its_run_from_the_row_that_has_it() {
        let switch = DownloadJob {
            verb: DownloadVerb::Switch,
            switch_to: Some(TOOL.into()),
            ..failed(GAME, "step_failed")
        };
        let mut of_another = detail();
        of_another["last_return"]["job_id"] = json!("another");
        for (left, entered, expected) in [
            (Some(detail()), None, "No space left on device"),
            (
                Some(of_another.clone()),
                Some(detail()),
                "No space left on device",
            ),
            (None, Some(detail()), "No space left on device"),
            (Some(of_another), None, "what Core says"),
        ] {
            let api = FakeCoreApi::new();
            for (path, answer) in [(GAME_DETAIL, left), (TOOL_DETAIL, entered)] {
                match answer {
                    Some(answer) => api.route(Method::Get, path, answer),
                    None => api.route_error(Method::Get, path, 404, "no such arrow"),
                }
            }
            let after = failed(LAST, "step_failed");
            let opened = opened(&api, vec![switch.clone(), after]);
            api.wait_call(Method::Get, LAST_DETAIL).await;
            assert_eq!(reasons(&opened.downloads), [expected, "what Core says"]);
        }
    }

    #[tokio::test]
    async fn a_dependency_that_failed_is_asked_for_the_run_of_the_job() {
        let api = FakeCoreApi::new();
        api.route(Method::Get, TOOL_DETAIL, detail());
        let mut job = failed(GAME, "dependency_failed");
        let named = Some(json!({"namespaces": [LAST, TOOL]}));
        job.failure = job.failure.map(|failure| DownloadFailure {
            detail: named,
            ..failure
        });
        job.finished_at = Some("2026-12-23T10:00:00Z".into());
        let later = DownloadJob {
            id: "later".into(),
            namespace: GAME.into(),
            stage: DownloadStage::Done,
            finished_at: Some("2026-12-23T11:00:00Z".into()),
            ..DownloadJob::default()
        };
        let opened = opened(&api, vec![job, later]);
        until_one_is_read(&opened.downloads).await;
        let expected = format!(
            "{LAST} couldn't be installed, \
             {TOOL} couldn't be installed: No space left on device"
        );
        assert_eq!(reasons(&opened.downloads)[0], expected);
        assert_eq!(api.calls_to(Method::Get, GAME_DETAIL), 0);
    }

    fn listed(namespace: &str) -> ArrowCatalogRecord {
        ArrowCatalogRecord {
            namespace: namespace.into(),
            ..ArrowCatalogRecord::default()
        }
    }

    #[tokio::test]
    async fn one_that_could_not_be_read_waits_for_its_own_job_or_row_or_a_new_connection() {
        type Change = fn(&Opened);
        let its_row: Change = |opened| {
            opened.arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state: ArrowState::Ready,
                ..RuntimeUpdate::default()
            });
        };
        let its_job: Change = |opened| {
            let downloads = &opened.downloads;
            let mut queue = downloads.of(LOCAL_CONNECTION_ID).queue;
            queue.jobs[0].target_ref = "v2".into();
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        };
        let its_connection: Change = |opened| opened.keeper.library_is_unknown();
        for change in [its_row, its_job, its_connection] {
            let api = FakeCoreApi::new();
            api.route_error(Method::Get, GAME_DETAIL, 500, "not now");
            let opened = opened(&api, vec![failed(GAME, "step_failed")]);
            let (downloads, arrows) = (&opened.downloads, &opened.arrows);
            api.wait_call(Method::Get, GAME_DETAIL).await;
            arrows.set_catalog(&[listed(GAME), listed(TOOL)]);
            let mut queue = downloads.of(LOCAL_CONNECTION_ID).queue;
            queue.jobs.push(failed(TOOL, "step_failed"));
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
            api.wait_call(Method::Get, TOOL_DETAIL).await;
            assert_eq!(api.calls_to(Method::Get, GAME_DETAIL), 2);
            api.route(Method::Get, GAME_DETAIL, detail());
            change(&opened);
            until_one_is_read(downloads).await;
            assert_eq!(
                reasons(downloads),
                ["No space left on device", "what Core says"]
            );
        }
    }
}
