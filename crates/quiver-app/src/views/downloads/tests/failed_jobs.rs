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
            last: Some(LastReturn {
                outcome: Outcome::Failed,
                steps: vec![StepProgress {
                    index: 0,
                    title: String::new(),
                    status: StepStatus::Failed,
                    step_type: "fetch".into(),
                    error: Some(message.into()),
                    note: None,
                    output: None,
                    download: None,
                }],
                ..LastReturn::default()
            }),
            ..DownloadJob::default()
        };
        app.read_with(cx, |app, _| {
            let jobs = vec![failed];
            let downloads = &app.services.downloads;
            downloads.show(LOCAL_CONNECTION_ID, jobs);
        });
        let (_, window) = open(cx, app.clone());
        window.run_until_parked();
        point_at(window, "downloads.tile.failed-caption");
        window.executor().advance_clock(APPEARS_AFTER);
        window.run_until_parked();
        assert_eq!(is_shown(window, "tooltip"), has_tooltip, "{message}");
    }
}
