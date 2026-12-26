use super::*;

const APPEARS_AFTER: Duration = Duration::from_millis(500);
const REASON: &str = "factorio.tar.gz: No space left on device, and what was there already could \
    not be taken away again because another program holds it open";

#[gpui::test]
async fn a_reason_that_is_cut_on_its_card_is_whole_in_its_tooltip(cx: &mut TestAppContext) {
    let (app, _) = core_app(cx).await;
    for (message, has_tooltip) in [("No space left", false), (REASON, true)] {
        let failed = DownloadJob {
            id: "failed".into(),
            namespace: GAME.into(),
            stage: DownloadStage::Failed,
            failure: Some(DownloadFailure {
                message: message.into(),
                ..DownloadFailure::default()
            }),
            ..DownloadJob::default()
        };
        app.read_with(cx, |app, _| {
            let queue = DownloadQueue {
                jobs: vec![failed],
                ..DownloadQueue::default()
            };
            let downloads = &app.services.downloads;
            downloads.set_queue(LOCAL_CONNECTION_ID, queue);
        });
        let (_, window) = open(cx, app.clone());
        window.run_until_parked();
        point_at(window, "downloads.tile.failed-caption");
        window.executor().advance_clock(APPEARS_AFTER);
        window.run_until_parked();
        assert_eq!(is_shown(window, "tooltip"), has_tooltip, "{message}");
    }
}
