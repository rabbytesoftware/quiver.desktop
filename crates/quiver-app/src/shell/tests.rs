use gpui::{px, size, Bounds, Pixels, TestAppContext, VisualTestContext};
use quiver_state::settings::SettingsTab;

use super::testing::{open, press, tap};
use crate::model::Route;

#[gpui::test]
async fn each_button_of_the_header_and_the_footer_does_its_work(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let settings = Route::Settings {
        tab: SettingsTab::General,
    };
    press("sidebar.settings", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &settings));
    press("sidebar.back", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &Route::Home));
    press("sidebar.forward", cx);
    app.read_with(cx, |app, _| assert_eq!(app.route(), &settings));
    press("sidebar.build", cx);
    app.read_with(cx, |app, _| assert!(app.console_open));
}

#[gpui::test]
async fn the_page_of_settings_follows_the_route_and_keeps_the_focus(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    cx.update(|window, _| window.activate_window());
    let shown = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        app.read_with(cx, |app, _| app.route().clone())
    };
    let of = |tab| Route::Settings { tab };
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::Remote), cx));
    assert_eq!(shown(cx), of(SettingsTab::Remote));
    press("settings.tab.general", cx);
    assert_eq!(shown(cx), of(SettingsTab::General));
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::Remote), cx));
    assert_eq!(shown(cx), of(SettingsTab::Remote));
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::General), cx));
    cx.run_until_parked();
    press("sidebar.search", cx);
    let before = cx.update(|window, cx| window.focused(cx));
    app.update(cx, |app, cx| app.navigate(of(SettingsTab::Engine), cx));
    cx.run_until_parked();
    assert!(before.is_some());
    assert_eq!(cx.update(|window, cx| window.focused(cx)), before);
    tap("escape", cx);
    assert_eq!(shown(cx), of(SettingsTab::Engine));
}

fn place(
    selector: String,
    cx: &mut VisualTestContext,
) -> Bounds<Pixels> {
    cx.debug_bounds(Box::leak(selector.into_boxed_str()))
        .unwrap()
}

#[gpui::test]
async fn the_words_of_a_large_card_follow_each_other_at_every_size(cx: &mut TestAppContext) {
    const GAP: Pixels = px(30.0);
    let arrow = |name: &str| Route::arrow(format!("github.com/rabbyte/{name}"));
    let cards = [
        ("home.featured", Route::Home),
        ("downloads.current", Route::Downloads),
        ("arrow.hero", arrow("grafana")),
        ("arrow.hero", arrow("minecraft")),
    ];
    for (width, height) in [(1440.0, 900.0), (800.0, 600.0)] {
        for (card, route) in cards.clone() {
            let (app, cx) = open(cx).await;
            cx.simulate_resize(size(px(width), px(height)));
            app.update(cx, |model, cx| model.navigate(route, cx));
            cx.run_until_parked();
            let source = place(format!("{card}.source"), cx);
            let name = place(format!("{card}.name"), cx);
            let description = place(format!("{card}.description"), cx);
            let at = format!("{card} at {width}");
            assert!(source.bottom() <= name.top(), "{at}");
            assert!(name.bottom() <= description.top(), "{at}");
            assert!(description.top() - name.bottom() <= GAP, "{at}");
            if width < 1440.0 {
                assert!(name.top() - source.bottom() <= GAP, "{at}");
            }
        }
    }
}
