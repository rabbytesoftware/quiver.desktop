use gpui::{px, TestAppContext};
use quiver_state::core_api::Method;
use quiver_ui::LargeCardFit;
use serde_json::json;

use crate::model::{banner_place, OpenedCard};
use crate::views::arrow_page::testing::{page_of, page_shown, path_of, PageRig};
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
