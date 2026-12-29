use tokio::sync::oneshot;

use super::*;
use crate::domain::{ActiveRun, DownloadStage};
use crate::downloads::DownloadStore;
use crate::dto::runtime::to_runtime_update;

const INSTALL: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/install";
const JAVA: &str = "github.com/acme/java@21";

fn installing_java() -> RuntimeUpdate {
    RuntimeUpdate {
        namespace: JAVA.into(),
        active_run: Some(ActiveRun {
            method: "_install".into(),
            ..ActiveRun::default()
        }),
        ..RuntimeUpdate::default()
    }
}

fn jobs(downloads: &DownloadStore) -> Vec<(String, DownloadStage)> {
    let jobs = downloads.of(LOCAL_CONNECTION_ID).jobs.into_iter();
    jobs.map(|job| (job.namespace, job.stage)).collect()
}

fn rig_that_needs_java() -> Rig {
    let rig = rig();
    rig.is_not_installed();
    rig.api.route(
        Method::Get,
        &format!("{PATH}/dependencies"),
        json!({"namespace": GAME, "dependencies": [{"namespace": JAVA, "type": "tool"}]}),
    );
    rig.api.route(Method::Get, "/v0/runtime", json!([]));
    rig
}

async fn jobs_after(refusal: Option<ApiError>) -> [Vec<(String, DownloadStage)>; 2] {
    let rig = rig_that_needs_java();
    let (answer, answered) = oneshot::channel::<()>();
    let answered = Mutex::new(Some(answered));
    rig.api.route_fn(Method::Post, INSTALL, move |_| {
        let answered = answered.lock().unwrap().take();
        let refusal = refusal.clone();
        async move {
            answered.unwrap().await.unwrap();
            let accepted = ApiResult {
                status: 202,
                data: None,
            };
            refusal.map_or(Ok(accepted), Err)
        }
    });
    let hear = |downloads: &DownloadStore| {
        downloads.hear(LOCAL_CONNECTION_ID, &installing_java(), 0);
    };
    hear(&rig.downloads);
    let starts = rig.starts.clone();
    let install = tokio::spawn(async move { starts.start(&request(Action::Install)).await });
    let mut changes = rig.downloads.store().subscribe();
    while jobs(&rig.downloads).len() < 2 {
        changes.changed().await.unwrap();
    }
    let meanwhile = jobs(&rig.downloads);
    answer.send(()).unwrap();
    drop(install.await.unwrap());
    [meanwhile, jobs(&rig.downloads)]
}

#[tokio::test]
async fn an_arrow_is_a_job_while_its_dependency_is_installed_also_when_the_answer_is_lost() {
    let installs = |row: &str| (row.to_owned(), DownloadStage::Installing);
    let both = || vec![installs(JAVA), installs(GAME)];
    let alone = || vec![installs(JAVA)];
    for (refusal, afterwards) in [
        (None, alone()),
        (Some(ApiError::new("no room left", 500)), alone()),
        (Some(ApiError::unanswered("no answer", 504)), both()),
    ] {
        let seen = jobs_after(refusal.clone()).await;
        assert_eq!(seen, [both(), afterwards], "{refusal:?}");
    }
}

fn failed_java(
    run: &str,
    step_type: &str,
) -> Value {
    json!({"namespace": JAVA, "state": "absent", "last_return": {
        "execution_id": run, "method": "_install", "outcome": "failed", "variables": {},
        "steps": [{
            "index": 0, "title": "", "status": "failed", "type": step_type, "error": "exit status 1"
        }]
    }})
}

#[tokio::test]
async fn an_install_that_failed_with_what_it_needs_names_that_and_its_reason() {
    let output = "/v0/runtime/github.com%2Facme%2Fjava%4021/output";
    let internal = || ApiError::new("internal error", 500);
    let need = |reason: &str| Error::NeedNotInstalled {
        namespace: JAVA.into(),
        reason: Some(reason.into()),
    };
    for (runtimes, expected) in [
        (json!([failed_java("2", "run")]), need("No space left")),
        (json!([failed_java("2", "fetch")]), need("exit status 1")),
        (json!([failed_java("1", "run")]), internal().into()),
        (json!([]), internal().into()),
    ] {
        let rig = rig_that_needs_java();
        rig.api.route(
            Method::Get,
            output,
            json!({"text": "Unpacking\nNo space left\n"}),
        );
        let before = serde_json::from_value(failed_java("1", "run")).unwrap();
        let before = to_runtime_update(before);
        rig.downloads.hear(LOCAL_CONNECTION_ID, &before, 0);
        rig.api.route(Method::Get, "/v0/runtime", runtimes);
        rig.api.route_fn(Method::Post, INSTALL, move |_| async {
            Err(ApiError::new("internal error", 500))
        });
        let answer = rig.starts.start(&request(Action::Install)).await;
        assert_eq!(answer, Err(expected));
    }
}
