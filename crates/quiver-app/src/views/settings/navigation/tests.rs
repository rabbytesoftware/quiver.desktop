use gpui::{px, size, TestAppContext};
use quiver_state::settings::{SettingsTab, TabGroup};

use crate::model::Route;
use crate::views::settings::testing::OpenSettings;

const NARROW: f32 = 520.0;
const HEIGHT: f32 = 900.0;

fn groups(open: &OpenSettings) -> Vec<TabGroup> {
    open.view
        .read_with(open.window, |view, _| view.navigation.groups.clone())
}

fn tab(open: &OpenSettings) -> SettingsTab {
    open.view
        .read_with(open.window, |view, _| view.navigation.tab)
}

#[gpui::test]
async fn every_tab_opens_with_a_press_and_is_the_page_the_window_is_on(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::General, cx).await;
    for (row, wanted) in [
        ("settings.tab.appearance", SettingsTab::Appearance),
        ("settings.tab.remote", SettingsTab::Remote),
        ("settings.tab.engine", SettingsTab::Engine),
        ("settings.tab.developer", SettingsTab::Developer),
        ("settings.tab.general", SettingsTab::General),
    ] {
        open.press(row);
        assert_eq!(tab(&open), wanted);
        assert_eq!(
            open.app(|app| app.route().clone()),
            Route::Settings { tab: wanted }
        );
    }
}

#[gpui::test]
async fn a_tab_is_not_a_step_back(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::General, cx).await;
    open.press("settings.tab.engine");
    open.app.update(open.window, |app, cx| app.back(cx));
    assert_eq!(open.app(|app| app.route().clone()), Route::Home);
}

#[gpui::test]
async fn words_leave_the_tabs_they_are_found_in_and_clearing_brings_all_back(
    cx: &mut TestAppContext
) {
    let mut open = OpenSettings::on(SettingsTab::General, cx).await;
    let all = groups(&open);
    open.press("settings.search");
    open.window.simulate_input("ports");
    open.window.run_until_parked();
    let found = groups(&open).into_iter().flat_map(|group| group.tabs);
    assert_eq!(found.collect::<Vec<_>>(), [SettingsTab::Engine]);
    assert_eq!(tab(&open), SettingsTab::Engine);
    open.press("settings.search-clear");
    assert_eq!(groups(&open), all);
    assert_eq!(tab(&open), SettingsTab::General);
}

#[gpui::test]
async fn the_tabs_can_be_pressed_in_a_narrow_window(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::General, cx).await;
    open.window.simulate_resize(size(px(NARROW), px(HEIGHT)));
    open.window.run_until_parked();
    let [general, appearance] = ["settings.tab.general", "settings.tab.appearance"]
        .map(|row| open.window.debug_bounds(row).unwrap());
    assert_eq!(general.top(), appearance.top());
    open.press("settings.tab.appearance");
    assert_eq!(tab(&open), SettingsTab::Appearance);
}
