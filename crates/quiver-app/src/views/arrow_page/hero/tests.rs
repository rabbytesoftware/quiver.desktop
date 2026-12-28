use gpui::{px, size, TestAppContext};
use quiver_state::core_api::Method;
use quiver_state::domain::{DownloadJob, DownloadQueue, DownloadStage};
use quiver_state::shell::SIDEBAR_DEFAULT;
use quiver_ui::LargeCardFit;
use serde_json::json;

use crate::model::{banner_place, OpenedCard, Route};
use crate::views::arrow_page::testing::{page_of, page_shown, path_of, PageRig};
use crate::views::open_app::OpenApp;
use crate::views::starting::testing::{core_app, GAME};

#[gpui::test]
async fn a_page_shows_the_banner_of_its_card_before_it_is_read(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    core.route_fn(Method::Get, &path_of(GAME), |_| std::future::pending());
    app.update(cx, |model, cx| {
        model.demo = false;
        let card = OpenedCard::example(GAME, "library.tile.game");
        model.open_card(card, cx);
    });
    let rig = page_of(app, core, GAME, cx);
    let (arrow, app) = (rig.arrow(), rig.app.clone());
    assert!(arrow.read_with(rig.window, |arrow, _| arrow.page().is_none()));
    let banner = app.read_with(rig.window, |app, _| {
        app.flight.place_of(&banner_place(GAME))
    });
    let banner = banner.expect("a place to land").size;
    assert!((banner.width - banner.height * 2.0).abs() < px(1.0));
}

#[gpui::test]
async fn the_card_of_another_host_is_not_drawn_before_the_page_is_read(cx: &mut TestAppContext) {
    let (app, core) = core_app(cx).await;
    for host in ["local", "lab"] {
        core.set_active_host(host);
        core.route_fn(Method::Get, &path_of(GAME), |_| std::future::pending());
    }
    app.update(cx, |model, cx| {
        model.demo = false;
        model.open_card(OpenedCard::example(GAME, "library.tile.game"), cx);
    });
    let mut rig = page_of(app, core, GAME, cx);
    let shown = |rig: &mut PageRig<'_>| {
        let app = rig.app.clone();
        rig.window.update(|window, cx| {
            app.read(cx).flight.begin_frame(window, cx);
            window.refresh();
        });
        rig.window.run_until_parked();
        app.read_with(rig.window, |app, _| {
            app.flight.place_of(&banner_place(GAME)).is_some()
        })
    };
    assert!(shown(&mut rig));
    rig.app
        .read_with(rig.window, |app, _| app.services.host.enter("lab"));
    rig.window.run_until_parked();
    assert!(!shown(&mut rig));
}

#[gpui::test]
async fn a_name_of_short_words_stays_on_one_line(cx: &mut TestAppContext) {
    let names = ["E2E Needs Tool", "E2E Broken"];
    let widths = [800.0, 1200.0, 1440.0];
    for (name, width) in names.map(|name| widths.map(|width| (name, width))).concat() {
        let mut rig = page_shown(&[(GAME, None)], json!({"name": name}), cx).await;
        rig.in_a_window_of(width);
        let mut bounds = |id| rig.window.debug_bounds(id).unwrap();
        let (card, words) = (bounds("arrow.hero"), bounds("arrow.hero.name"));
        let fit = LargeCardFit::page(f32::from(card.size.width));
        assert!(words.size.height < px(1.5 * fit.title), "{name} {width}");
    }
}

#[gpui::test]
async fn every_button_of_the_banner_is_as_high_as_the_block_of_a_job(cx: &mut TestAppContext) {
    const AROUND_THE_PAGE: f32 = 88.0;
    const ROW: [&str; 2] = ["progress-block", "arrow.job.cancel"];
    let mut rig = page_shown(&[(GAME, None)], json!({}), cx).await;
    let widths = [700.0, 761.0, 816.0, 900.0, 901.0, 1152.0];
    let totals = [Some(168_000_000), None];
    for (card, total) in widths
        .into_iter()
        .flat_map(|card| totals.map(|total| (card, total)))
    {
        let waiting = DownloadJob {
            id: "job-1".into(),
            namespace: GAME.into(),
            stage: DownloadStage::Queued,
            position: Some(0),
            total,
            ..DownloadJob::default()
        };
        let queue = DownloadQueue {
            jobs: vec![waiting],
            ..DownloadQueue::default()
        };
        rig.app.read_with(rig.window, |app, _| {
            app.services.downloads.set_queue("local", queue);
        });
        rig.in_a_window_of(card + AROUND_THE_PAGE + SIDEBAR_DEFAULT as f32);
        let hero = rig.window.debug_bounds("arrow.hero").unwrap();
        assert_eq!(hero.size.width, px(card));
        let row = ROW.map(|part| rig.window.debug_bounds(part).unwrap().size);
        assert_eq!(row[0].height, px(44.0), "{total:?} at {card}");
        assert_eq!(row[1], size(px(44.0), px(44.0)), "{total:?} at {card}");
    }
}

#[gpui::test]
async fn the_words_of_a_notice_have_the_width_of_their_line_in_every_window(
    cx: &mut TestAppContext
) {
    let failed = Route::arrow("github.com/rabbyte/factorio");
    let mut open = OpenApp::on(failed, cx).await;
    for width in [1000.0, 1384.0, 1900.0] {
        open.is_as_large_as((width, 900.0));
        let parts = [
            "arrow.notice.line",
            "arrow.notice.words",
            "arrow.notice.close",
        ];
        let [line, words, close] = parts.map(|part| open.window.debug_bounds(part).expect(part));
        assert_eq!(words, line, "{width}");
        assert_eq!(close.left() - line.right(), px(10.0), "{width}");
    }
}
