use std::collections::HashMap;

use gpui::TestAppContext;
use quiver_state::domain::ConnectionStatus;
use quiver_state::shell::{SidebarPresence, SidebarSide};

use super::*;
use crate::demo::route;
use crate::model::Route;
use crate::views::open_app::OpenApp;

type Edges = [f32; 2];

const WIDTHS: [f32; 3] = [800.0, 1384.0, 2560.0];
const TALL: f32 = 2400.0;
const SNAPPED_BY: f32 = 1.0;

const BANNERS: [(&str, &str); 4] = [
    ("home", "home.featured"),
    ("downloads", "downloads.current"),
    (
        "collection:github.com/rabbyte/game-servers",
        "collection.hero",
    ),
    ("arrow:github.com/rabbyte/minecraft", "arrow.hero"),
];
const SHEETS: [(&str, &str); 5] = [
    ("library", "library.sheet"),
    ("search:server", "search.sheet"),
    ("recommended", "recommended.sheet"),
    ("collections", "collections.sheet"),
    ("arrow:github.com/nobody/nothing", "arrow.sheet"),
];
const SIDEBARS: [(SidebarPresence, SidebarSide); 3] = [
    (SidebarPresence::Docked, SidebarSide::Left),
    (SidebarPresence::Docked, SidebarSide::Right),
    (SidebarPresence::Hidden, SidebarSide::Left),
];

fn stand_the_sidebar(
    open: &mut OpenApp<'_>,
    (presence, side): (SidebarPresence, SidebarSide),
) {
    open.app.update(open.window, |app, cx| {
        app.shell.sidebar = presence;
        app.shell.sidebar_side = side;
        cx.notify();
    });
    open.window.run_until_parked();
}

fn edges_of(
    open: &mut OpenApp<'_>,
    name: &'static str,
) -> Edges {
    let place = open.window.debug_bounds(name).expect(name);
    [place.left(), place.right()].map(f32::from)
}

fn content_of(
    open: &mut OpenApp<'_>,
    sheet: &'static str,
) -> Edges {
    let [left, right] = edges_of(open, sheet);
    [left + SIDE, right - SIDE]
}

fn go_to(
    open: &mut OpenApp<'_>,
    page: &str,
) {
    let route = route::parse(page).unwrap_or(Route::Home);
    open.app
        .update(open.window, |app, cx| app.navigate(route, cx));
    open.window.run_until_parked();
}

fn middle_beside_the_sidebar(
    open: &mut OpenApp<'_>,
    width: f32,
) -> Edges {
    let shell = open.app.read_with(open.window, |app, _| app.shell);
    let sidebar = shell.docked_width(f64::from(width)) as f32;
    let room = width - sidebar;
    let start = match shell.sidebar_side {
        SidebarSide::Left => sidebar,
        SidebarSide::Right => 0.0,
    };
    let content = room.min(WIDEST) - 2.0 * SIDE;
    let left = start + (room - content) / 2.0;
    [left, left + content]
}

fn assert_in_the_middle(
    open: &mut OpenApp<'_>,
    seen: &[(&str, Edges)],
    width: f32,
) {
    let [left, right] = middle_beside_the_sidebar(open, width);
    let (_, first) = seen[0];
    let is_near = |has: f32, wanted: f32| (has - wanted).abs() <= SNAPPED_BY;
    assert!(
        is_near(first[0], left) && is_near(first[1], right),
        "{first:?} at {width}, not {left} to {right}"
    );
    let same: Vec<_> = seen.iter().map(|(name, _)| (*name, first)).collect();
    assert_eq!(seen, same, "at {width}");
}

async fn at_every_width_and_sidebar(
    cx: &mut TestAppContext,
    look: impl Fn(&mut OpenApp<'_>) -> Vec<(&'static str, Edges)>,
) {
    let mut open = OpenApp::on(Route::Home, cx).await;
    for sidebar in SIDEBARS {
        stand_the_sidebar(&mut open, sidebar);
        for width in WIDTHS {
            open.is_as_large_as((width, TALL));
            let seen = look(&mut open);
            assert_in_the_middle(&mut open, &seen, width);
        }
    }
}

#[gpui::test]
async fn the_edges_of_the_banner_are_the_same_on_every_page(cx: &mut TestAppContext) {
    at_every_width_and_sidebar(cx, |open| {
        let mut seen = Vec::new();
        for (page, banner) in BANNERS {
            go_to(open, page);
            seen.push((banner, edges_of(open, banner)));
        }
        for (page, sheet) in SHEETS {
            go_to(open, page);
            seen.push((sheet, content_of(open, sheet)));
        }
        seen
    })
    .await;
}

#[gpui::test]
async fn the_placeholder_of_a_banner_has_the_edges_of_the_banner(cx: &mut TestAppContext) {
    at_every_width_and_sidebar(cx, |open| {
        open.app.read_with(open.window, |app, _| {
            app.home.store().update(|home| *home = Default::default());
            app.services.downloads.store().update(HashMap::clear);
        });
        let mut seen = Vec::new();
        for (page, banner) in [
            ("home", "home.awaited"),
            ("downloads", "downloads.current.awaited"),
        ] {
            go_to(open, page);
            seen.push((banner, edges_of(open, banner)));
        }
        seen
    })
    .await;
}

#[gpui::test]
async fn the_page_of_a_lost_connection_has_the_edges_of_every_page(cx: &mut TestAppContext) {
    at_every_width_and_sidebar(cx, |open| {
        open.app.read_with(open.window, |app, _| {
            let status = &app.services.status;
            status.set_status(ConnectionStatus::Disconnected);
        });
        go_to(open, "library");
        let label = "page.disconnected.label";
        vec![(label, edges_of(open, label))]
    })
    .await;
}
