use gpui::TestAppContext;
use quiver_state::domain::{DownloadJob, DownloadQueue, DownloadStage};
use serde_json::json;

use super::{ALONE, HOST, JOB};
use crate::views::arrow_page::testing::page_shown;
use crate::views::starting::testing::GAME;

#[gpui::test]
async fn nothing_moves_on_the_banner_when_a_job_waits_for_an_app_and_goes_on(
    cx: &mut TestAppContext
) {
    let mut before = None;
    for waiting_for in [None, Some(GAME.to_owned()), None] {
        let rig = page_shown(&ALONE, json!({}), cx).await;
        let job = DownloadJob {
            id: JOB.into(),
            namespace: GAME.into(),
            stage: DownloadStage::Installing,
            waiting_for,
            ..DownloadJob::default()
        };
        let queue = DownloadQueue {
            jobs: vec![job],
            ..DownloadQueue::default()
        };
        rig.app.update(rig.window, |model, _| {
            model.services.downloads.set_queue(HOST, queue);
        });
        rig.window.run_until_parked();
        let places = ["arrow.hero", "progress-block", "progress-done"]
            .map(|part| rig.window.debug_bounds(part).unwrap());
        assert_eq!(*before.get_or_insert(places), places);
    }
}
