use std::time::Duration;

use gpui::{TestAppContext, VisualTestContext};
use quiver_state::settings::SettingsTab;
use quiver_ui::ToastKind;

use super::testing::{open, press, tap};
use crate::model::Route;

#[gpui::test]
fn each_button_of_the_header_and_the_footer_does_its_work(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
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
fn the_page_of_settings_follows_the_route_and_keeps_the_focus(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
    cx.update(|window, _| window.activate_window());
    let shown = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        app.read_with(cx, |app, _| app.route().clone())
    };
    let of = |tab| Route::Settings { tab };
    press("sidebar.tab.remote", cx);
    assert_eq!(shown(cx), of(SettingsTab::Remote));
    press("settings.tab.general", cx);
    assert_eq!(shown(cx), of(SettingsTab::General));
    press("sidebar.tab.remote", cx);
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

#[gpui::test]
fn a_toast_waits_until_the_window_is_the_active_one(cx: &mut TestAppContext) {
    const A_TOAST: Duration = Duration::from_millis(2600);
    let (app, cx) = open(cx);
    app.update(cx, |app, cx| app.show_toast(ToastKind::Error, "unseen", cx));
    let after_its_time = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.executor().advance_clock(A_TOAST);
        cx.run_until_parked();
        app.read_with(cx, |app, _| app.toast())
    };
    let unseen = Some((ToastKind::Error, "unseen".into()));
    assert_eq!(after_its_time(cx), unseen);
    cx.update(|window, _| window.activate_window());
    cx.deactivate_window();
    assert_eq!(after_its_time(cx), unseen);
    cx.update(|window, _| window.activate_window());
    assert_eq!(after_its_time(cx), None);
}
