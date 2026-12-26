use gpui::{point, px, Bounds, Pixels};
use gpui::{Entity, Modifiers, ScrollDelta, ScrollWheelEvent, TestAppContext, VisualTestContext};
use quiver_state::domain::ConnectionStatus::{self, Disconnected, Ready, Starting};
use quiver_state::domain::QUIVER_DESKTOP_NAMESPACE;
use quiver_state::first_launch::FirstLaunch;
use quiver_state::settings::SettingsTab;

use super::testing::{open, open_with, press};
use crate::model::{AppModel, Route};
use crate::views::remote::testing::{app_with_lab, until};

const DOWN: f32 = 300.0;

fn is(
    status: ConnectionStatus,
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.read_with(cx, |app, _| app.services.status.set_status(status));
    cx.run_until_parked();
}

fn go_to(
    route: Route,
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
) {
    app.update(cx, |app, cx| app.navigate(route, cx));
    cx.run_until_parked();
}

fn scrolled(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> Pixels {
    app.read_with(cx, |app, _| app.page_scroll.offset().y)
}

fn missing(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> bool {
    app.read_with(cx, |app, _| app.is_core_missing_on_the_page())
}

#[gpui::test]
async fn every_page_of_core_and_no_other_says_that_core_is_away(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let of_core = [
        Route::Home,
        Route::Recommended,
        Route::Search { query: "a".into() },
        Route::Downloads,
        Route::Library,
        Route::Collections,
        Route::Collection { id: "a".into() },
        Route::arrow("github.com/a/b"),
    ];
    for route in of_core {
        go_to(route.clone(), &app, cx);
        for (status, is_missing) in [(Disconnected, true), (Starting, false), (Ready, false)] {
            is(status, &app, cx);
            assert_eq!(missing(&app, cx), is_missing, "{route:?} {status:?}");
        }
    }
    is(Disconnected, &app, cx);
    for tab in [SettingsTab::General, SettingsTab::Engine] {
        go_to(Route::Settings { tab }, &app, cx);
        assert!(!missing(&app, cx), "{tab:?}");
    }
}

#[gpui::test]
async fn the_first_launch_says_that_core_is_away_too(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    app.update(cx, |app, cx| {
        app.begin_first_launch();
        cx.notify();
    });
    for route in [Route::FirstLaunch, Route::arrow(QUIVER_DESKTOP_NAMESPACE)] {
        go_to(route.clone(), &app, cx);
        for (status, is_missing) in [(Disconnected, true), (Starting, false), (Ready, false)] {
            is(status, &app, cx);
            assert_eq!(missing(&app, cx), is_missing, "{route:?} {status:?}");
        }
    }
}

#[gpui::test]
async fn the_engine_s_settings_put_the_first_launch_off(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    app.update(cx, |app, cx| {
        FirstLaunch::save_begun(app.services.key_value.as_ref()).unwrap();
        app.begin_first_launch();
        cx.notify();
    });
    is(Disconnected, &app, cx);
    assert_eq!(cx.debug_bounds("first-launch.back"), None);
    press("first-launch.error.engine", cx);
    let tab = SettingsTab::Engine;
    let now = |cx: &VisualTestContext| {
        app.read_with(cx, |app, _| (app.first_launch, app.route().clone()))
    };
    assert_eq!(now(cx), (FirstLaunch::Over, Route::Settings { tab }));
    app.read_with(cx, |app, _| {
        let services = &app.services;
        let next_start = FirstLaunch::load(services.key_value.as_ref(), services.data_folder);
        assert_ne!(next_start, FirstLaunch::Over);
    });
    app.update(cx, |app, cx| app.back(cx));
    cx.run_until_parked();
    assert_eq!(now(cx), (FirstLaunch::Over, Route::Home));
}

#[gpui::test]
async fn a_page_comes_back_as_it_was_and_where_it_was_scrolled(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let position = cx
        .debug_bounds("page")
        .map(|page: Bounds<Pixels>| page.center());
    cx.simulate_event(ScrollWheelEvent {
        position: position.unwrap(),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-DOWN))),
        modifiers: Modifiers::none(),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
    assert_eq!(scrolled(&app, cx), px(-DOWN));
    assert_eq!(cx.debug_bounds("page.disconnected.title"), None);

    is(Disconnected, &app, cx);
    assert!(cx.debug_bounds("page.disconnected.title").is_some());
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    is(Ready, &app, cx);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert_eq!(scrolled(&app, cx), px(-DOWN));

    go_to(Route::Library, &app, cx);
    assert_eq!(scrolled(&app, cx), px(0.0));
}

#[gpui::test]
async fn the_page_without_a_core_leads_to_the_engine_and_back(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    go_to(Route::Library, &app, cx);
    is(Disconnected, &app, cx);
    press("library.error.engine", cx);
    let route = |cx: &VisualTestContext| app.read_with(cx, |app, _| app.route().clone());
    let tab = SettingsTab::Engine;
    assert_eq!(route(cx), Route::Settings { tab });
    app.update(cx, |app, cx| app.back(cx));
    cx.run_until_parked();
    press("library.back", cx);
    assert_eq!(route(cx), Route::Home);
}

#[gpui::test]
async fn try_again_connects_to_the_host_again_from_every_page(cx: &mut TestAppContext) {
    let (app, backend) = app_with_lab(cx).await;
    let (app, cx) = open_with(app, cx);
    let pages = [
        (Route::arrow("github.com/a/b"), "arrow.error.retry"),
        (Route::Library, "library.error.retry"),
        (Route::Home, "home.error.retry"),
    ];
    for (before, (route, button)) in pages.into_iter().enumerate() {
        go_to(route, &app, cx);
        is(Disconnected, &app, cx);
        press(button, cx);
        until(&app, cx, |crossing| !crossing.is_under_way()).await;
        let asked = backend.call_count("switch_connection local");
        assert_eq!(asked, before + 1, "{button}");
    }
}
