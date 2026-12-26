use gpui::size;

use super::*;

#[gpui::test]
async fn nothing_moves_when_a_job_waits_for_an_app_and_goes_on(cx: &mut TestAppContext) {
    let mut before = None;
    for waiting_for in [None, Some(GAME.to_owned()), None] {
        let (app, _) = core_app(cx).await;
        let job = |id: &str| DownloadJob {
            id: id.into(),
            namespace: GAME.into(),
            stage: DownloadStage::Installing,
            total: Some(1),
            received: 1,
            waiting_for: waiting_for.clone(),
            ..DownloadJob::default()
        };
        let queue = DownloadQueue {
            jobs: vec![job("now"), job("then")],
            ..DownloadQueue::default()
        };
        app.read_with(cx, |app, _| {
            let downloads = &app.services.downloads;
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        });
        let (_, window) = open(cx, app);
        window.run_until_parked();
        let places = [
            "downloads.current",
            "downloads.progress",
            "downloads.tile.then",
        ]
        .map(|part| window.debug_bounds(part).expect(part));
        assert_eq!(*before.get_or_insert(places), places);
    }
}

const TWO_LINES: f32 = 33.0;

fn waits_for(
    id: &str,
    app: &str,
) -> DownloadJob {
    DownloadJob {
        id: id.into(),
        namespace: GAME.into(),
        stage: DownloadStage::Installing,
        total: Some(1),
        received: 1,
        waiting_for: Some(format!("github.com/acme/{app}")),
        ..DownloadJob::default()
    }
}

async fn open_with_jobs(
    jobs: Vec<DownloadJob>,
    cx: &mut TestAppContext,
) -> &mut VisualTestContext {
    let (app, _) = core_app(cx).await;
    let queue = DownloadQueue {
        jobs,
        ..DownloadQueue::default()
    };
    app.read_with(cx, |app, _| {
        let downloads = &app.services.downloads;
        downloads.set_queue(LOCAL_CONNECTION_ID, queue);
    });
    open(cx, app).1
}

#[gpui::test]
async fn a_wait_under_a_queued_card_keeps_its_end_for_an_app_with_a_long_name(
    cx: &mut TestAppContext
) {
    let long = "a-very-long-name".repeat(16);
    for width in [1200.0, 800.0] {
        let jobs = vec![waits_for("now", &long), waits_for("then", &long)];
        let window = open_with_jobs(jobs, cx).await;
        window.simulate_resize(size(px(width), px(900.0)));
        window.run_until_parked();
        let card = window.debug_bounds("downloads.tile.then").unwrap();
        let painted = (1..long.len()).rev().find_map(|kept| {
            let sentence = format!("Waiting for {}… to close", &long[..kept]);
            let bounds = window.debug_bounds(sentence.leak());
            bounds.filter(|bounds| bounds.size.width == card.size.width)
        });
        let painted = painted.unwrap_or_else(|| panic!("{width}: the end is lost"));
        assert!(painted.size.height <= px(TWO_LINES), "{width}: {painted:?}");
        assert_eq!(painted.right(), card.right(), "{width}");
    }
}

#[gpui::test]
async fn a_wait_for_an_app_with_a_long_name_stays_in_the_bar(cx: &mut TestAppContext) {
    let long = "a-very-long-name".repeat(16);
    let window = open_with_jobs(vec![waits_for("now", &long)], cx).await;
    for width in [1200.0, 800.0] {
        window.simulate_resize(size(px(width), px(900.0)));
        window.run_until_parked();
        let [bar, sentence] = ["downloads.progress", "dot-bar-sentence"]
            .map(|part| window.debug_bounds(part).expect(part));
        assert!(sentence.size.width > px(0.0));
        assert_eq!(sentence.right(), bar.right() - px(16.0), "{width}");
    }
}
