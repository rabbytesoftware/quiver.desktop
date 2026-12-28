use gpui::TestAppContext;
use quiver_state::settings::{RemoteControl, SettingsTab};
use quiver_state::shell::{SidebarPresence, SidebarSide};
use quiver_state::theme::ThemeMode;

use crate::model::{AppModel, Route};
use crate::views::open_app::{OpenApp, Place, Rows, DESIGNED};

const COLUMN: [Place; 10] = [
    ("settings.search", [338.0, 96.0, 190.0, 30.0]),
    ("Client.group", [338.0, 144.0, 190.0, 20.0]),
    ("settings.tab.general", [338.0, 170.0, 190.0, 30.0]),
    ("settings.tab.appearance", [338.0, 200.0, 190.0, 30.0]),
    ("settings.tab.remote", [338.0, 230.0, 190.0, 30.0]),
    ("Engine.group", [338.0, 282.0, 190.0, 20.0]),
    ("settings.tab.engine", [338.0, 308.0, 190.0, 30.0]),
    ("Developer.group", [338.0, 360.0, 190.0, 20.0]),
    ("settings.tab.developer", [338.0, 386.0, 190.0, 30.0]),
    ("settings.language.row", [560.0, 124.2, 780.0, 52.0]),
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
    let rows: [Rows; 7] = [
        ("Language.heading", [96.0, 28.2]),
        ("settings.language.label", [131.5, 18.0]),
        ("settings.language.description", [151.5, 17.4]),
        ("settings.language", [132.2, 36.0]),
        ("Arrows.heading", [208.2, 28.2]),
        ("About.heading", [320.5, 28.2]),
        ("settings.about.check", [460.5, 36.0]),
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
    let field: [Place; 1] = [("theme-field", [560.0, 200.2, 342.0, 342.0])];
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
        ("remote.control", [1306.0, 140.2, 34.0, 20.0]),
        ("remote.row.local", [560.0, 240.4, 780.0, 58.0]),
        ("remote.row.mock-home-lab", [560.0, 298.4, 780.0, 58.0]),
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
    let field: [Place; 1] = [("settings.engine.port-start", [1244.0, 132.2, 96.0, 36.0])];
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

fn title_of(open: &mut OpenApp<'_>) -> [f32; 2] {
    let title = open.window.debug_bounds("page-title").expect("a title");
    [title.left(), title.top()].map(f32::from)
}

fn go_to(
    open: &mut OpenApp<'_>,
    route: Route,
) {
    open.app
        .update(open.window, |app, cx| app.navigate(route, cx));
    open.window.run_until_parked();
}

#[gpui::test]
async fn settings_have_the_edges_and_the_title_of_every_other_page(cx: &mut TestAppContext) {
    use SidebarPresence::{Docked, Hidden};
    use SidebarSide::{Left, Right};
    let mut open = OpenApp::on(Route::Downloads, cx).await;
    for (presence, side) in [(Docked, Left), (Docked, Right), (Hidden, Left)] {
        for width in [1000.0, 1384.0, 2560.0] {
            open.app.update(open.window, |app, cx| {
                app.shell.sidebar = presence;
                app.shell.sidebar_side = side;
                cx.notify();
            });
            open.is_as_large_as((width, DESIGNED.1));
            go_to(&mut open, Route::Downloads);
            let title = title_of(&mut open);
            let banner = open.window.debug_bounds("downloads.current");
            let banner = banner.expect("a large card");
            let tab = SettingsTab::General;
            go_to(&mut open, Route::Settings { tab });
            let [column, row] = ["settings.search", "settings.language.row"]
                .map(|name| open.window.debug_bounds(name).expect(name));
            let case = format!("{presence:?} {side:?} {width}");
            assert_eq!(title_of(&mut open), title, "{case}");
            let edges = [column.left(), row.right()];
            assert_eq!(edges, [banner.left(), banner.right()], "{case}");
        }
    }
}
