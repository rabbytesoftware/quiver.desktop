use quiver_state::domain::ConnectionStatus;
use quiver_state::downloads::OutsideRead;

use super::*;

const LEFT: &str = "/v0/arrow/github.com%2Fzen-browser%2Fdesktop%40b";
const ZEN: &str = "github.com/zen-browser/desktop@b";

fn two_jobs(app: &AppModel) {
    let job = |id: &str| DownloadJob {
        id: id.into(),
        namespace: ZEN.into(),
        stage: DownloadStage::Done,
        ..DownloadJob::default()
    };
    let queue = DownloadQueue {
        paused: false,
        jobs: vec![job("1"), job("2")],
    };
    let services = &app.services;
    services.status.set_status(ConnectionStatus::Ready);
    services.arrows.set_catalog(&[]);
    services.downloads.set_queue(LOCAL_CONNECTION_ID, queue);
}

async fn left_the_library(cx: &mut TestAppContext) -> (Entity<AppModel>, FakeCoreApi) {
    let (app, core) = core_app(cx).await;
    app.update(cx, |app, _| app.demo = false);
    (app, core)
}

fn names(view: &DownloadsView) -> Vec<String> {
    let finished = view.page.finished.iter();
    finished.map(|card| card.tile.name.clone()).collect()
}

#[gpui::test]
async fn two_jobs_of_an_arrow_that_left_the_library_are_read_with_one_request(
    cx: &mut TestAppContext
) {
    let (app, core) = left_the_library(cx).await;
    core.route(
        Method::Get,
        LEFT,
        json!({
            "namespace": ZEN, "name": "Zen Browser", "description": "", "state": "absent",
            "resolved_ref": "1.28b", "user_installed": false,
        }),
    );
    core.route(
        Method::Get,
        &format!("{LEFT}/manifest"),
        json!({
            "namespace": ZEN, "name": "Zen Browser", "targets": {},
            "manifest": {"metadata": {"media": {
                "icon": "https://zen.test/i.png", "banner": "https://zen.test/b.png"
            }}},
        }),
    );
    app.read_with(cx, |app, _| two_jobs(app));
    let (view, window) = open(cx, app.clone());
    wait_for(&view, window, |view| names(view) == ["Zen Browser"; 2]).await;
    let tile = view.read_with(window, |view, _| view.page.finished[0].tile.clone());
    assert_eq!(
        (tile.icon.as_deref(), tile.banner.as_deref()),
        (
            Some("https://zen.test/i.png"),
            Some("https://zen.test/b.png")
        )
    );
    let (again, window) = show_in_window(window, |window, cx| {
        DownloadsView::new(app.clone(), window, cx)
    });
    window.run_until_parked();
    assert_eq!(again.read_with(window, |view, _| names(view)).len(), 2);
    assert_eq!(core.calls_to(Method::Get, LEFT), 1);
}

#[gpui::test]
async fn an_arrow_nobody_answers_for_is_asked_for_once_and_keeps_its_letter(
    cx: &mut TestAppContext
) {
    let (app, core) = left_the_library(cx).await;
    core.route_error(Method::Get, LEFT, 404, "no such arrow");
    app.read_with(cx, |app, _| two_jobs(app));
    let (view, window) = open(cx, app.clone());
    wait_for(&app, window, |app| {
        let downloads = app.services.downloads.of(LOCAL_CONNECTION_ID);
        downloads.outside.read_of(ZEN) == Some(&OutsideRead::Unanswered)
    })
    .await;
    window.run_until_parked();
    assert_eq!(
        view.read_with(window, |view, _| names(view)),
        ["desktop"; 2]
    );
    assert_eq!(core.calls_to(Method::Get, LEFT), 1);
}
