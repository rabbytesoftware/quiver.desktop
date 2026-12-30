mod leaving;
mod places;
mod pressing_twice;
mod settings_in_the_shell;
mod walk;
mod walking;
mod words_and_buttons;

use gpui::TestAppContext;
use quiver_state::core_api::Method;
use quiver_state::settings::preferences::{load_lists_unfit, load_locale};
use quiver_state::settings::{QuiverPart, SettingsTab};
use quiver_state::shell::SidebarSide;
use quiver_state::theme::{ManualTheme, Scheme, ThemeChoice, ThemeMode};
use quiver_theme::gradient::{pages, SpaceTheme};

use super::core::testing::{check_of, stable, update_of, with_two_versions};
use super::testing::OpenSettings;

fn saved_theme(open: &OpenSettings) -> ThemeChoice {
    open.app(|app| ThemeChoice::load(app.services.key_value.as_ref()))
}

fn saved_language(open: &OpenSettings) -> String {
    let language = open.app(|app| load_locale(app.services.key_value.as_ref()));
    language.as_stored().to_owned()
}

#[gpui::test]
async fn the_language_picked_is_kept(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::General, cx).await;
    assert_eq!(saved_language(&open), "system");
    open.pick("settings.language", "English");
    assert_eq!(saved_language(&open), "en");
}

#[gpui::test]
async fn what_does_not_fit_the_host_is_listed_once_that_is_switched_on(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::General, cx).await;
    let kept = |open: &OpenSettings| {
        open.app(|app| {
            let store = app.services.key_value.as_ref();
            [app.lists_unfit(), load_lists_unfit(store)]
        })
    };
    assert_eq!(kept(&open), [false; 2]);
    open.press("settings.unfit-arrows");
    assert_eq!(kept(&open), [true; 2]);
    open.press("settings.unfit-arrows");
    assert_eq!(kept(&open), [false; 2]);
}

#[gpui::test]
async fn one_press_checks_both_parts_of_quiver(cx: &mut TestAppContext) {
    let (app, api) = with_two_versions(cx).await;
    let mut open = OpenSettings::of(app, api, SettingsTab::General, cx);
    open.press("settings.about.check");
    for part in QuiverPart::ALL {
        open.api.wait_call(Method::Patch, &check_of(part)).await;
    }
}

#[gpui::test]
async fn a_newer_version_is_installed_from_the_row_of_its_part(cx: &mut TestAppContext) {
    let (app, api) = with_two_versions(cx).await;
    let mut open = OpenSettings::of(app, api, SettingsTab::General, cx);
    for (part, button, namespace) in [
        (QuiverPart::Core, "settings.about.core.update", stable()),
        (
            QuiverPart::Desktop,
            "settings.about.desktop.update",
            QuiverPart::Desktop.namespace().to_owned(),
        ),
    ] {
        open.find_a_release(part);
        open.press(button);
        let update = update_of(&namespace);
        open.api.wait_call(Method::Post, &update).await;
    }
}

#[gpui::test]
async fn the_editor_shows_in_manual_and_what_it_makes_is_kept(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Appearance, cx).await;
    assert!(open.window.debug_bounds("theme-field").is_none(), "in Auto");
    open.press("settings.theme.manual");
    open.press("theme-swatch-0-0");
    open.press("theme-scheme-dark");
    let mut look = SpaceTheme::default();
    look.field_mut().apply(&pages()[0][0]);
    let wanted = ThemeChoice {
        mode: ThemeMode::Manual,
        manual: ManualTheme {
            look,
            scheme: Scheme::Dark,
        },
    };
    assert_eq!(saved_theme(&open), wanted);
    open.press("settings.theme.auto");
    assert_eq!(saved_theme(&open).manual, wanted.manual, "kept while Auto");
}

#[gpui::test]
async fn the_side_picked_moves_the_sidebar(cx: &mut TestAppContext) {
    let mut open = OpenSettings::on(SettingsTab::Appearance, cx).await;
    let side = |open: &OpenSettings| open.app(|app| app.shell.sidebar_side);
    open.press("settings.side.right");
    assert_eq!(side(&open), SidebarSide::Right);
    open.press("settings.side.left");
    assert_eq!(side(&open), SidebarSide::Left);
}
