use tokio::sync::oneshot;

use super::*;
use crate::domain::{ActiveRun, DownloadStage};
use crate::downloads::DownloadStore;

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

async fn jobs_after(refusal: Option<ApiError>) -> [Vec<(String, DownloadStage)>; 2] {
    let rig = rig();
    rig.change_detail(|detail| {
        detail["state"] = json!("absent");
        detail["active_run"] = Value::Null;
    });
    rig.api.route(
        Method::Get,
        &format!("{PATH}/dependencies"),
        json!({"namespace": GAME, "dependencies": [{"namespace": JAVA, "type": "tool"}]}),
    );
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
