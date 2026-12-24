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
fn the_x_of_a_pinned_toast_closes_it_under_the_pointer_and_by_keyboard(cx: &mut TestAppContext) {
    let (app, cx) = open(cx);
    let closes: [fn(&mut VisualTestContext); 2] = [
        |cx| press("remote.toast.close", cx),
        |cx| {
            cx.update(|window, _| window.focus_prev());
            tap("enter", cx);
        },
    ];
    for close in closes {
        app.update(cx, |app, cx| app.pin_toast(ToastKind::Error, "stays", cx));
        cx.run_until_parked();
        close(cx);
        assert_eq!(app.read_with(cx, |app, _| app.toast()), None);
    }
}
