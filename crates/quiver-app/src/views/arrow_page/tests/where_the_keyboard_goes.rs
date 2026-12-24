use gpui::{TestAppContext, VisualTestContext};
use quiver_state::arrow_details::settings_dialog::SettingsSection;
use quiver_state::core_api::Method;
use quiver_state::domain::ArrowState;
use serde_json::json;

use super::{turn, ALONE};
use crate::model::AppModel;
use crate::views::arrow_page::inspect_dialog::INSPECT;
use crate::views::arrow_page::settings_dialog::SETTINGS;
use crate::views::arrow_page::testing::{page_shown, PageRig};
use crate::views::starting::testing::{press, press_key, PageAndModals, STOP_GAME, UNINSTALL_GAME};

const INSTALL_GAME: &str = "/v0/runtime/github.com%2Facme%2Fgame%40stable/install";
const PLACE_OF_THE_MAIN_ACTION: usize = 2;
const PLACE_OF_SETTINGS: usize = 4;

fn on_the_page_by_keyboard<'a>(
    rig: &'a mut PageRig<'_>,
    place: usize,
) -> &'a mut VisualTestContext {
    let window = PageAndModals::in_a_window(rig.page.clone(), rig.app.clone(), rig.window);
    (0..place).for_each(|_| window.update(|window, _| window.focus_next()));
    window.run_until_parked();
    window
}

#[gpui::test]
async fn a_start_that_became_a_stop_under_a_dialog_is_not_pressed(cx: &mut TestAppContext) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    let (app, page, core) = (rig.app.clone(), rig.page.clone(), rig.core.clone());
    let window = on_the_page_by_keyboard(&mut rig, PLACE_OF_THE_MAIN_ACTION);
    page.update(window, |page, cx| {
        page.open_settings(SettingsSection::General, cx);
    });
    window.run_until_parked();
    turn(&app, ArrowState::Running, window);
    app.update(window, |app, cx| app.close_modal(SETTINGS, cx));
    window.run_until_parked();
    press_key(window, "enter");
    press_key(window, "enter");
    assert_eq!(core.calls_to(Method::Post, STOP_GAME), 0);
    window.simulate_keystrokes("tab");
    press_key(window, "enter");
    core.wait_call(Method::Post, STOP_GAME).await;
}

#[gpui::test]
async fn after_an_uninstall_the_keyboard_is_on_settings_and_not_on_install(
    cx: &mut TestAppContext
) {
    let mut rig = page_shown(&ALONE, json!({}), cx).await;
    let (app, core) = (rig.app.clone(), rig.core.clone());
    let window = on_the_page_by_keyboard(&mut rig, PLACE_OF_SETTINGS);
    let is_asked = |app: &AppModel| app.modals.is_open(SETTINGS);
    press_key(window, "enter");
    assert!(app.read_with(window, |app, _| is_asked(app)));
    press(window, "arrow.settings.uninstall");
    core.wait_call(Method::Post, UNINSTALL_GAME).await;
    turn(&app, ArrowState::Absent, window);
    assert!(!app.read_with(window, |app, _| is_asked(app)));
    press_key(window, "enter");
    press_key(window, "enter");
    assert!(app.read_with(window, |app, _| is_asked(app)));
    press_key(window, "escape");
    press_key(window, "tab");
    press_key(window, "enter");
    assert!(app.read_with(window, |app, _| app.modals.is_open(INSPECT)));
    assert_eq!(core.calls_to(Method::Post, INSTALL_GAME), 0);
}
