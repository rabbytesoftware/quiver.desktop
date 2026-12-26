use std::time::Duration;

use gpui::{px, size, Entity, TestAppContext, VisualTestContext};
use quiver_state::console::CoreVersions;
use quiver_state::domain::{ConnectionStatus, LOCAL_CONNECTION_ID, QUIVER_DESKTOP_NAMESPACE};
use quiver_state::library::merging::{CatalogUpdate, LibraryRead};
use quiver_state::library::placement::{Dragged, Landing};
use quiver_state::settings::RemoteControl;
use quiver_state::shell::SidebarSide;
use quiver_state::sidebar::OverviewEvent;
use quiver_theme::Mode;

use super::AppShell;
use crate::demo::testing::demo_app;
use crate::model::{AppModel, Route};
use crate::views::sidebar::testing::record;
use crate::window::testing::{rooted, wear};

const WINDOW: [f32; 2] = [1384.0, 844.0];
const STILL: Duration = Duration::from_millis(500);
const FOLDER: &str = "folder";
const NEAR: f32 = 0.51;
const EDGE: f32 = 8.0;
const TOGGLE_LEFT: f32 = if cfg!(target_os = "macos") {
    78.0
} else {
    EDGE
};

type Row = (&'static str, [f32; 4]);

fn place(
    app: &Entity<AppModel>,
    cx: &mut TestAppContext,
) {
    app.update(cx, |app, _| {
        app.demo = false;
        app.remote_control = RemoteControl::On;
        let services = &app.services;
        let names = ["a/one", "a/two", "a/three"];
        services
            .arrows
            .set_catalog(&names.map(|name| record(name, name)));
        let (status, arrows) = services.arrows.with_status();
        services.library.follow(&CatalogUpdate {
            host: LOCAL_CONNECTION_ID,
            status,
            arrows: &arrows,
            replaced: &[],
            read: LibraryRead::Complete(&[]),
        });
        services.library.edit(|tree| {
            tree.add_folder(FOLDER, "Weekend servers");
            tree.drop_at(
                &Dragged::Arrow("a/three".into()),
                &Landing::Into(FOLDER.into()),
            );
        });
    });
}

async fn open(cx: &mut TestAppContext) -> (Entity<AppModel>, &mut VisualTestContext) {
    let app = demo_app(cx).await;
    cx.update(|cx| {
        wear(cx, Mode::Light);
    });
    place(&app, cx);
    let model = app.clone();
    let (_, cx) = rooted(cx, |window, cx| AppShell::new(model, window, cx));
    let [width, height] = WINDOW;
    cx.simulate_resize(size(px(width), px(height)));
    change(&app, cx, |_, _| {});
    (app, cx)
}

fn change(
    app: &Entity<AppModel>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut AppModel, &mut gpui::Context<AppModel>),
) {
    app.update(cx, |app, cx| {
        change(app, cx);
        cx.notify();
    });
    cx.run_until_parked();
    cx.executor().advance_clock(STILL);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn found(
    name: &'static str,
    cx: &mut VisualTestContext,
) -> [f32; 4] {
    let bounds = cx.debug_bounds(name).expect(name);
    [
        bounds.left(),
        bounds.top(),
        bounds.size.width,
        bounds.size.height,
    ]
    .map(f32::from)
}

fn compare(
    wanted: &[Row],
    cx: &mut VisualTestContext,
) {
    let off: Vec<_> = wanted
        .iter()
        .map(|(name, wanted)| (name, found(name, cx), wanted))
        .filter(|(_, found, wanted)| {
            let mut sides = found.iter().zip(*wanted);
            sides.any(|(found, wanted)| (found - wanted).abs() > NEAR)
        })
        .collect();
    assert!(off.is_empty(), "name, found, wanted: {off:#?}");
}

#[gpui::test]
async fn everything_in_the_sidebar_has_its_place(cx: &mut TestAppContext) {
    let (_, cx) = open(cx).await;
    compare(
        &[
            ("sidebar", [0.0, 0.0, 294.0, 844.0]),
            ("page", [294.0, 0.0, 1090.0, 844.0]),
            ("sidebar.toggle", [TOGGLE_LEFT, 8.0, 28.0, 28.0]),
            ("sidebar.back", [228.0, 8.0, 28.0, 28.0]),
            ("sidebar.forward", [258.0, 8.0, 28.0, 28.0]),
            ("sidebar.search", [8.0, 50.0, 278.0, 34.0]),
            ("sidebar.mode.discover", [10.0, 92.0, 90.0, 30.0]),
            ("sidebar.mode.library", [102.0, 92.0, 90.0, 30.0]),
            ("sidebar.mode.downloads", [194.0, 92.0, 90.0, 30.0]),
            ("mode-pill", [10.0, 92.0, 90.0, 30.0]),
            ("sidebar.folder.folder", [6.0, 132.0, 282.0, 36.0]),
            ("sidebar.folder.folder.name", [37.0, 142.0, 244.0, 16.0]),
            ("sidebar.row.a/three", [20.0, 172.0, 268.0, 36.0]),
            ("sidebar.row.a/three.picture", [27.0, 181.0, 18.0, 18.0]),
            ("sidebar.row.a/three.name", [51.0, 182.0, 230.0, 16.0]),
            ("sidebar.row.a/one", [6.0, 212.0, 282.0, 36.0]),
            ("sidebar.row.a/one.picture", [13.0, 221.0, 18.0, 18.0]),
            ("sidebar.row.a/one.name", [37.0, 222.0, 244.0, 16.0]),
            ("sidebar.settings", [8.0, 806.0, 28.0, 28.0]),
            ("sidebar.hosts", [38.0, 806.0, 28.0, 28.0]),
        ],
        cx,
    );
}

#[gpui::test]
async fn long_versions_stay_inside_the_sidebar_at_every_width(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    let version = "stable-2026-10-13-598-g42d87f0a1b2c3d4e5f60718293a4b5c6d7e8f9012";
    for width in [250.0, 294.0, 460.0, 640.0] {
        for (side, sidebar) in [
            (SidebarSide::Left, 0.0),
            (SidebarSide::Right, WINDOW[0] - width),
        ] {
            change(&app, cx, |app, _| {
                app.core_versions.set(Some(CoreVersions {
                    version: version.into(),
                    channel: "stable".into(),
                    ..CoreVersions::default()
                }));
                app.shell.set_side(side);
                app.shell.commit_width(f64::from(width));
            });
            let [x, y, long, height] = found("sidebar.build", cx);
            assert_eq!((y, height), (803.0, 34.0));
            assert!(x >= sidebar + EDGE, "{side:?} {width}: {x}");
            assert!(
                x + long <= sidebar + width - EDGE,
                "{side:?} {width}: {long}"
            );
        }
    }
}

#[gpui::test]
async fn the_hosts_push_the_sidebar_aside(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    change(&app, cx, |app, cx| {
        app.turn_overview(OverviewEvent::HostButton, cx);
    });
    compare(
        &[
            ("sidebar", [110.0, 0.0, 294.0, 844.0]),
            ("hosts.tab.local", [8.0, 47.0, 94.0, 65.0]),
            ("hosts.tab.mock-home-lab", [8.0, 115.0, 94.0, 65.0]),
            ("sidebar.newFolder", [118.0, 802.0, 278.0, 36.0]),
        ],
        cx,
    );
}

#[gpui::test]
async fn a_library_that_is_away_is_told_in_the_first_row_alone(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    change(&app, cx, |app, _| {
        app.services.arrows.reset();
        app.services
            .status
            .set_status(ConnectionStatus::Disconnected);
    });
    compare(&[("sidebar.notice", [6.0, 132.0, 282.0, 38.0])], cx);
}

#[gpui::test]
async fn a_hidden_sidebar_leaves_the_window_to_the_page(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    change(&app, cx, AppModel::hide_sidebar);
    compare(&[("page", [0.0, 0.0, 1384.0, 844.0])], cx);
}

#[gpui::test]
async fn the_page_without_a_core_has_its_buttons_below_the_sentence(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    change(&app, cx, |app, _| {
        app.services
            .status
            .set_status(ConnectionStatus::Disconnected);
        app.services.arrows.reset();
        app.services.arrows.set_catalog_error();
        app.home.store().update(|home| {
            home.data = None;
            home.error = Some("away".into());
        });
    });
    compare(
        &[("page.disconnected.label", [338.0, 120.0, 1002.0, 12.0])],
        cx,
    );
    let [title, reason, retry, engine] = [
        "page.disconnected.title",
        "page.disconnected.reason",
        "home.error.retry",
        "home.error.engine",
    ]
    .map(|name| found(name, cx));
    assert_eq!([title[0], title[1], title[3]], [338.0, 142.0, 88.0]);
    assert_eq!([reason[0], reason[1]], [338.0, 248.0]);
    let above_the_buttons = retry[1] - (reason[1] + reason[3]);
    assert!((above_the_buttons - 18.0).abs() < NEAR, "{retry:?}");
    assert_eq!([retry[0], retry[3]], [338.0, 36.0]);
    assert_eq!(engine[0], retry[0] + retry[2] + 10.0);
}

#[gpui::test]
async fn quiver_s_card_stands_in_the_middle_at_the_first_launch(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    change(&app, cx, |app, _| app.begin_first_launch());
    let card = "first-launch.tile.github.com/rabbytesoftware/quiver.desktop";
    let [x, y, width, height] = found(card, cx);
    assert_eq!((x, width), (676.0, 326.0));
    assert!((y + height / 2.0 - WINDOW[1] / 2.0).abs() < NEAR, "{y}");
    compare(&[("first-launch.slot", [6.0, 132.0, 282.0, 36.0])], cx);
}

#[gpui::test]
async fn quiver_s_page_starts_at_the_top_at_the_first_launch(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    change(&app, cx, |app, cx| {
        app.begin_first_launch();
        app.navigate(Route::arrow(QUIVER_DESKTOP_NAMESPACE), cx);
    });
    let [x, y, width, _] = found("arrow.hero", cx);
    assert_eq!([x, y, width], [338.0, 44.0, 1002.0]);
    let [x, _, width, _] = found("arrow.side-card", cx);
    assert_eq!([x, width], [1000.0, 340.0]);
}

#[gpui::test]
async fn an_unread_library_shows_bars_and_not_its_empty_slot(cx: &mut TestAppContext) {
    let (app, cx) = open(cx).await;
    change(&app, cx, |app, _| {
        app.services.library.edit(|tree| tree.nodes.clear());
        app.services.arrows.reset();
    });
    compare(
        &[
            ("sidebar.unread.0", [12.0, 142.0, 202.5, 20.0]),
            ("sidebar.unread.4", [12.0, 254.0, 162.0, 20.0]),
        ],
        cx,
    );
}
