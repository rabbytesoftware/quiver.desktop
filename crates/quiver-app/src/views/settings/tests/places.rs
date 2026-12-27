use gpui::TestAppContext;
use quiver_state::settings::{RemoteControl, SettingsTab};
use quiver_state::theme::ThemeMode;

use crate::model::{AppModel, Route};
use crate::views::open_app::{OpenApp, Place, Rows, DESIGNED};

const COLUMN: [Place; 10] = [
    ("settings.search", [348.0, 96.0, 190.0, 30.0]),
    ("Client.group", [348.0, 144.0, 190.0, 20.0]),
    ("settings.tab.general", [348.0, 170.0, 190.0, 30.0]),
    ("settings.tab.appearance", [348.0, 200.0, 190.0, 30.0]),
    ("settings.tab.remote", [348.0, 230.0, 190.0, 30.0]),
    ("Engine.group", [348.0, 282.0, 190.0, 20.0]),
    ("settings.tab.engine", [348.0, 308.0, 190.0, 30.0]),
    ("Developer.group", [348.0, 360.0, 190.0, 20.0]),
    ("settings.tab.developer", [348.0, 386.0, 190.0, 30.0]),
    ("settings.language.row", [570.0, 124.2, 760.0, 52.0]),
];

async fn open(
    tab: SettingsTab,
    cx: &mut TestAppContext,
) -> OpenApp<'_> {
    OpenApp::on(Route::Settings { tab }, cx).await
}

#[gpui::test]
async fn the_column_and_the_first_row_of_general_stand_where_they_are_designed(
    cx: &mut TestAppContext
) {
    let mut open = open(SettingsTab::General, cx).await;
    assert_eq!(open.places(&COLUMN), COLUMN);
    let rows: [Rows; 6] = [
        ("Language.heading", [96.0, 28.2]),
        ("settings.language.label", [131.5, 18.0]),
        ("settings.language.description", [151.5, 17.4]),
        ("settings.language", [132.2, 36.0]),
        ("About.heading", [208.2, 28.2]),
        ("settings.about.check", [348.4, 36.0]),
    ];
    assert_eq!(open.rows(&rows), rows);
}

#[gpui::test]
async fn the_chips_and_the_editor_of_a_theme_stand_where_they_are_designed(
    cx: &mut TestAppContext
) {
    let mut open = open(SettingsTab::Appearance, cx).await;
    open.app.update(open.window, |app, cx| {
        app.theme.choice.mode = ThemeMode::Manual;
        cx.notify();
    });
    open.window.run_until_parked();
    let field: [Place; 1] = [("theme-field", [570.0, 200.2, 342.0, 342.0])];
    assert_eq!(open.places(&field), field);
    let chips: [Rows; 2] = [
        ("settings.theme.auto", [136.2, 28.0]),
        ("settings.theme.manual", [136.2, 28.0]),
    ];
    assert_eq!(open.rows(&chips), chips);
}

#[gpui::test]
async fn the_connections_stand_where_they_are_designed(cx: &mut TestAppContext) {
    let mut open = open(SettingsTab::Remote, cx).await;
    let turn_on = |app: &mut AppModel, cx: &mut gpui::Context<AppModel>| {
        app.turn_remote_control(RemoteControl::On, cx);
    };
    open.app.update(open.window, turn_on);
    open.window.run_until_parked();
    let places: [Place; 3] = [
        ("remote.control", [1296.0, 140.2, 34.0, 20.0]),
        ("remote.row.local", [570.0, 240.4, 760.0, 58.0]),
        ("remote.row.mock-home-lab", [570.0, 298.4, 760.0, 58.0]),
    ];
    assert_eq!(open.places(&places), places);
    let buttons: [Rows; 2] = [
        ("remote.row.mock-home-lab.switch", [309.4, 36.0]),
        ("remote.row.mock-home-lab.remove", [309.4, 36.0]),
    ];
    assert_eq!(open.rows(&buttons), buttons);
}

#[gpui::test]
async fn the_first_controls_of_the_other_pages_stand_where_they_are_designed(
    cx: &mut TestAppContext
) {
    let mut open = open(SettingsTab::Engine, cx).await;
    let field: [Place; 1] = [("settings.engine.port-start", [1234.0, 132.2, 96.0, 36.0])];
    assert_eq!(open.places(&field), field);
}

#[gpui::test]
async fn the_column_becomes_a_strip_when_the_page_is_600_wide(cx: &mut TestAppContext) {
    const AROUND_THE_CONTENT: f32 = 294.0 + 2.0 * 44.0;
    let mut open = open(SettingsTab::General, cx).await;
    for (content, wanted) in [
        (601.0, [("settings.search", [338.0, 96.0, 190.0, 30.0])]),
        (600.0, [("settings.search", [338.0, 96.0, 600.0, 30.0])]),
    ] {
        open.is_as_large_as((AROUND_THE_CONTENT + content, DESIGNED.1));
        assert_eq!(open.places(&wanted), wanted, "{content}");
    }
}

#[gpui::test]
async fn the_title_the_column_and_the_rows_are_one_block_in_the_middle(cx: &mut TestAppContext) {
    const BLOCK: f32 = 982.0;
    let mut open = open(SettingsTab::General, cx).await;
    for (width, left) in [(1384.0, 348.0), (1600.0, 456.0), (2560.0, 936.0)] {
        open.is_as_large_as((width, DESIGNED.1));
        let row = "settings.language.row";
        let edges = ["page-title", "settings.search", row].map(|name| {
            let place = open.window.debug_bounds(name).expect(name);
            f32::from(place.left())
        });
        assert_eq!(edges, [left, left, left + 222.0], "{width}");
        let end = open.window.debug_bounds(row).expect(row).right();
        assert_eq!(f32::from(end), left + BLOCK, "{width}");
    }
}
