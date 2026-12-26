use gpui::prelude::*;
use gpui::{
    div, point, px, size, App, AvailableSpace, FontWeight, Pixels, TestAppContext,
    VisualTestContext, Window,
};
use quiver_state::domain::{DownloadJob, DownloadQueue, DownloadStage};
use quiver_ui::CutText;
use serde_json::json;

use super::{ALONE, HOST, JOB};
use crate::views::arrow_page::testing::{page_shown, PageRig};
use crate::views::starting::testing::GAME;

const ROOMY: f32 = 2000.0;

fn installs(
    rig: &PageRig<'_>,
    waiting_for: Option<String>,
) {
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
    rig.app.read_with(rig.window, |model, _| {
        model.services.downloads.set_queue(HOST, queue);
    });
    rig.window.run_until_parked();
}

#[gpui::test]
async fn nothing_moves_on_the_banner_when_a_job_waits_for_an_app_and_goes_on(
    cx: &mut TestAppContext
) {
    let mut before = None;
    for waiting_for in [None, Some(GAME.to_owned()), None] {
        let rig = page_shown(&ALONE, json!({}), cx).await;
        installs(&rig, waiting_for);
        let [hero, block, done] = ["arrow.hero", "progress-block", "progress-done"]
            .map(|part| rig.window.debug_bounds(part).unwrap());
        let places = (hero, block.origin, block.size.height, done);
        assert_eq!(*before.get_or_insert(places), places);
    }
}

fn whole_width(
    sentence: &'static str,
    window: &mut VisualTestContext,
) -> Pixels {
    let space = size(px(ROOMY), px(ROOMY)).map(AvailableSpace::Definite);
    let words = move |_: &mut Window, _: &mut App| {
        let words = div().debug_selector(|| "whole".into());
        let words = words.text_size(px(14.0)).font_weight(FontWeight::SEMIBOLD);
        div()
            .flex()
            .child(words.flex_none().child(CutText::new(sentence)))
    };
    window.draw(point(px(0.0), px(0.0)), space, words);
    window.debug_bounds("whole").unwrap().size.width
}

#[gpui::test]
async fn the_sentence_of_a_wait_has_the_room_beside_the_buttons(cx: &mut TestAppContext) {
    const AROUND: f32 = 32.0;
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    let whole = whole_width("Waiting for e2e-desktop to close", rig.window);
    let long = "a-very-long-name".repeat(16);
    for width in [1200.0, 800.0] {
        rig.in_a_window_of(width);
        let widths = ["e2e-desktop", &long].map(|name| {
            installs(&rig, Some(format!("github.com/acme/{name}")));
            let [words, block, verb] = ["arrow.hero.actions", "progress-block", "progress-verb"]
                .map(|part| rig.window.debug_bounds(part).unwrap());
            assert!(block.right() <= words.right(), "{width}: {name}");
            assert_eq!(block.size.width, verb.size.width + px(AROUND));
            block.size.width
        });
        assert_eq!(widths[0], whole + px(AROUND), "{width}");
        assert!(
            px(180.0) < widths[0] && widths[0] < widths[1],
            "{width}: {widths:?}"
        );
    }
}
