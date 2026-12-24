use std::time::Duration;

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use quiver_state::core_api::FakeCoreApi;
use quiver_state::domain::{ArrowState, Extends, RuntimeUpdate, LOCAL_CONNECTION_ID};
use quiver_state::library::merging::{CatalogUpdate, LibraryRead};
use quiver_state::library::placement::{Dragged, Landing};
use quiver_state::library::tree::LibraryTree;
use quiver_state::persistence::ArrowCatalogRecord;
use quiver_theme::Mode;

use super::Sidebar;
use crate::demo::testing::demo_app;
use crate::model::AppModel;
use crate::views::starting::testing::{core_app, wait_for, GAME};
use crate::window::testing::{rooted, wear};

pub(super) const APP: &str = "github.com/acme/app";
pub(super) const THEME: &str = "github.com/acme/dark";
pub(super) const OTHER: &str = "github.com/acme/other";
const FOLD: Duration = Duration::from_millis(180);
pub(super) const OLD_FOLDER: &str = "Work";
pub(super) const FOLDER: &str = "folder-1";

fn record(
    namespace: &str,
    name: &str,
) -> ArrowCatalogRecord {
    ArrowCatalogRecord {
        connection_id: LOCAL_CONNECTION_ID.into(),
        namespace: namespace.into(),
        name: name.into(),
        version: "v1".into(),
        ..ArrowCatalogRecord::default()
    }
}

fn fill(
    app: &Entity<AppModel>,
    cx: &mut TestAppContext,
) {
    let theme = ArrowCatalogRecord {
        parent: Some(APP.into()),
        extends: Some(Extends {
            namespace: APP.into(),
            extension_type: "theme".into(),
        }),
        ..record(THEME, "Dark")
    };
    app.read_with(cx, |app, _| {
        let services = &app.services;
        services
            .arrows
            .set_catalog(&[record(APP, "App"), theme, record(OTHER, "Other")]);
        let (status, arrows) = services.arrows.with_status();
        services.library.follow(&CatalogUpdate {
            host: LOCAL_CONNECTION_ID,
            status,
            arrows: &arrows,
            replaced: &[],
            read: LibraryRead::Complete(&[]),
        });
        services.library.edit(|tree| {
            tree.add_folder(FOLDER, OLD_FOLDER);
            tree.drop_at(&Dragged::Arrow(APP.into()), &Landing::Into(FOLDER.into()));
        });
    });
}

pub(super) fn shown<'a>(
    app: &Entity<AppModel>,
    cx: &'a mut TestAppContext,
) -> (Entity<Sidebar>, &'a mut VisualTestContext) {
    let app = app.clone();
    let (sidebar, cx) = rooted(cx, |window, cx| Sidebar::new(app, window, cx));
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    (sidebar, cx)
}

pub(super) fn open(
    cx: &mut TestAppContext
) -> (Entity<AppModel>, Entity<Sidebar>, &mut VisualTestContext) {
    cx.executor().allow_parking();
    let app = demo_app(cx);
    cx.update(|cx| wear(cx, Mode::Light));
    fill(&app, cx);
    let (sidebar, cx) = shown(&app, cx);
    (app, sidebar, cx)
}

pub(super) fn let_it_fold(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(FOLD);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

pub(super) fn press(
    selector: &'static str,
    cx: &mut VisualTestContext,
) {
    let at = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_click(at, Modifiers::none());
    let_it_fold(cx);
}

pub(super) fn tree_of(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> LibraryTree {
    app.read_with(cx, |app, _| app.services.library.store().snapshot())
}

pub(super) fn folder_names(
    app: &Entity<AppModel>,
    cx: &VisualTestContext,
) -> Vec<String> {
    let tree = tree_of(app, cx);
    tree.folders().map(|folder| folder.name.clone()).collect()
}

pub(super) async fn menu_opened(
    sidebar: &Entity<Sidebar>,
    cx: &mut VisualTestContext,
) {
    wait_for(sidebar, cx, |sidebar| sidebar.menu_open_on.is_some()).await;
}

pub(super) fn open_with_core(
    cx: &mut TestAppContext
) -> (FakeCoreApi, Entity<Sidebar>, &mut VisualTestContext) {
    let (app, core) = core_app(cx);
    app.update(cx, |app, _| {
        app.demo = false;
        let services = &app.services;
        services.arrows.set_catalog(&[record(GAME, "Game")]);
        services.arrows.seed_initial_state(RuntimeUpdate {
            namespace: GAME.into(),
            state: ArrowState::Running,
            ..RuntimeUpdate::default()
        });
        services.library.edit(|tree| {
            tree.drop_at(&Dragged::Arrow(GAME.into()), &Landing::End);
        });
    });
    let (sidebar, cx) = shown(&app, cx);
    (core, sidebar, cx)
}
