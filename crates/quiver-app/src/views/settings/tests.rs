use gpui::{TestAppContext, VisualTestContext};
use quiver_state::settings::SettingsTab;

use super::SettingsView;
use crate::model::Route;
use crate::shell::testing::tap;
use crate::views::menus::testing::MenuInHand;
use crate::views::remote::testing::{app_with_lab, arrived};
use crate::window::testing::rooted;

const TABS_BEFORE_REMOTE: usize = 3;
const PRESSES_TO_THE_MENU_OF_LAB: usize = 4;

fn press_times(
    key: &str,
    times: usize,
    cx: &mut VisualTestContext,
) {
    for _ in 0..times {
        tap(key, cx);
    }
}

#[gpui::test]
async fn a_person_reaches_the_hosts_and_switches_with_the_keyboard_alone(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    cx.update(crate::menu::install);
    let (app, backend) = app_with_lab(cx).await;
    let model = app.clone();
    app.update(cx, |app, cx| {
        let tab = SettingsTab::General;
        app.navigate(Route::Settings { tab }, cx);
    });
    let (view, cx) = rooted(cx, |_, cx| SettingsView::new(model, cx));
    cx.update(|window, _| window.activate_window());
    press_times("tab", TABS_BEFORE_REMOTE, cx);
    tap("enter", cx);
    view.read_with(cx, |view, _| assert_eq!(view.tab, SettingsTab::Remote));
    press_times("tab", PRESSES_TO_THE_MENU_OF_LAB, cx);
    tap("enter", cx);
    menu.pick("Switch to this connection", cx);
    arrived(&app, cx).await;
    assert_eq!(backend.call_count("switch_connection lab"), 1);
}
