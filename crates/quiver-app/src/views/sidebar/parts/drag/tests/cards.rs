use gpui::{point, px, AppContext, Entity, TestAppContext, VisualTestContext};
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::LOCAL_CONNECTION_ID;
use quiver_state::library::merging::{CatalogUpdate, LibraryRead};
use quiver_state::library::tree::{Folder, TreeNode};
use quiver_ui::ToastKind;
use quiver_ui::{AlertAnswer, AlertRole};
use serde_json::json;

use super::card_beside::{CardBeside, CARD, PAGE};
use super::hand::{at, carry, is_at_rest, let_go};
use crate::model::AppModel;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::menus::testing::MenuInHand;
use crate::views::sidebar::testing::record;
use crate::views::sidebar::Sidebar;
use crate::views::starting::testing::{
    core_app, is_not_installed, wait_for, GAME, GAME_PATH, UNINSTALL_GAME,
};
use crate::window::testing::rooted;

const NEW: &str = "github.com/acme/new";
const NEW_ROW: &str = "github.com/acme/new@stable";
const NEW_PATH: &str = "/v0/arrow/github.com%2Facme%2Fnew";
const NEW_MANIFEST: &str = "/v0/arrow/github.com%2Facme%2Fnew/manifest";
const GAME_IN_THE_LIST: &str = "sidebar.row.github.com/acme/game@stable";
const FOLDER_ROW: &str = "sidebar.folder.f";

struct Rig<'a> {
    app: Entity<AppModel>,
    core: FakeCoreApi,
    sidebar: Entity<Sidebar>,
    cx: &'a mut VisualTestContext,
}

fn catalog(
    app: &AppModel,
    rows: &[&str],
) {
    let records: Vec<_> = rows.iter().map(|row| record(row, "Game")).collect();
    let services = &app.services;
    services.arrows.set_catalog(&records);
    let (status, arrows) = services.arrows.with_status();
    services.library.follow(&CatalogUpdate {
        host: LOCAL_CONNECTION_ID,
        status,
        arrows: &arrows,
        replaced: &[],
        read: LibraryRead::Complete(&[]),
    });
}

impl<'a> Rig<'a> {
    fn new(
        arrow: &'static str,
        name: &'static str,
        cx: &'a mut TestAppContext,
    ) -> Self {
        let (app, core) = core_app(cx);
        app.update(cx, |app, _| {
            app.demo = false;
            app.services.library.enter(LOCAL_CONNECTION_ID);
            catalog(app, &[GAME]);
            app.services.library.edit(|tree| tree.add_folder("f", "F"));
        });
        let model = app.clone();
        let (beside, cx) = rooted(cx, move |window, cx| CardBeside {
            sidebar: cx.new(|cx| Sidebar::new(model.clone(), window, cx)),
            app: model,
            arrow,
            name,
        });
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let sidebar = beside.read_with(cx, |beside, _| beside.sidebar.clone());
        Self {
            app,
            core,
            sidebar,
            cx,
        }
    }

    fn drop_card_at(
        &mut self,
        row: &'static str,
    ) {
        let (from, to) = (at(CARD, 0.5, self.cx), at(row, 0.5, self.cx));
        carry(from, to, self.cx);
        let_go(to, self.cx);
    }

    fn leave_the_row_on_the_page(&mut self) {
        let (from, to) = (at(GAME_IN_THE_LIST, 0.5, self.cx), at(PAGE, 0.5, self.cx));
        carry(from, to, self.cx);
        let_go(to, self.cx);
        assert!(is_at_rest(&self.sidebar, self.cx));
    }

    fn nodes(&self) -> Vec<TreeNode> {
        self.app.read_with(self.cx, |app, _| {
            app.services.library.store().snapshot().nodes
        })
    }

    fn toast(&self) -> Option<String> {
        self.app.read_with(self.cx, |app, _| {
            let (kind, line) = app.toast()?;
            assert_eq!(kind, ToastKind::Success);
            Some(line.to_string())
        })
    }
}

fn folder(arrows: &[&str]) -> TreeNode {
    TreeNode::Folder(Folder {
        id: "f".into(),
        name: "F".into(),
        open: true,
        arrows: arrows.iter().map(|arrow| (*arrow).into()).collect(),
    })
}

#[gpui::test]
async fn a_card_adds_its_arrow_where_it_is_dropped(cx: &mut TestAppContext) {
    let mut rig = Rig::new(NEW, "New", cx);
    let detail = json!({
        "namespace": NEW, "name": "New", "description": "", "tags": null,
        "state": "absent", "user_installed": false
    });
    rig.core.route(Method::Get, NEW_PATH, detail);
    let manifest = json!({
        "namespace": NEW, "name": "New", "tags": null, "variables": [], "targets": {},
        "manifest": {}
    });
    rig.core.route(Method::Get, NEW_MANIFEST, manifest);
    rig.core.route_status(Method::Post, NEW_PATH, 201, None);
    rig.drop_card_at(FOLDER_ROW);
    rig.core.wait_call(Method::Post, NEW_PATH).await;
    let app = rig.app.clone();
    wait_for(&app, rig.cx, |app| app.toast().is_some()).await;
    assert_eq!(rig.toast().as_deref(), Some("Added New to your Library."));
    assert_eq!(rig.nodes(), [folder(&[]), TreeNode::arrow(GAME)]);
    rig.app
        .read_with(rig.cx, |app, _| catalog(app, &[GAME, NEW_ROW]));
    rig.cx.run_until_parked();
    assert_eq!(rig.nodes(), [folder(&[NEW_ROW]), TreeNode::arrow(GAME)]);
}

#[gpui::test]
fn a_card_of_the_library_moves_nothing(cx: &mut TestAppContext) {
    let mut rig = Rig::new("github.com/acme/game", "Game", cx);
    let before = rig.nodes();
    rig.drop_card_at(FOLDER_ROW);
    assert_eq!(
        rig.toast().as_deref(),
        Some("Game is already in your Library.")
    );
    assert_eq!((rig.nodes(), rig.core.calls()), (before, Vec::new()));
}

#[gpui::test]
fn a_card_that_is_let_go_beside_the_list_adds_nothing(cx: &mut TestAppContext) {
    let rig = Rig::new(NEW, "New", cx);
    let from = at(CARD, 0.5, rig.cx);
    for to in [at("sidebar.search", 0.5, rig.cx), at(PAGE, 0.5, rig.cx)] {
        carry(from, to, rig.cx);
        let_go(to, rig.cx);
        assert_eq!((rig.toast(), rig.core.calls()), (None, Vec::new()));
    }
}

#[gpui::test]
async fn a_row_on_the_page_asks_what_its_arrow_allows(cx: &mut TestAppContext) {
    let (menu, alert) = cx.update(|cx| (MenuInHand::install(cx), AlertInHand::install(cx)));
    let mut rig = Rig::new(NEW, "New", cx);
    is_not_installed(&rig.core);
    rig.leave_the_row_on_the_page();
    menu.opened().await;
    assert_eq!(menu.labels(), ["Game", "Remove from Library"]);
    menu.pick("Remove from Library", rig.cx);
    let question = alert.question().expect("the system asks");
    assert_eq!(
        (question.title.as_ref(), question.role),
        ("Remove Game?", AlertRole::Destructive)
    );
    assert_eq!(rig.core.calls_to(Method::Delete, GAME_PATH), 0);
    alert.answer(AlertAnswer::Go, rig.cx);
    rig.core.wait_call(Method::Delete, GAME_PATH).await;
}

#[gpui::test]
async fn an_installed_row_on_the_page_can_be_uninstalled(cx: &mut TestAppContext) {
    let menu = cx.update(MenuInHand::install);
    let mut rig = Rig::new(NEW, "New", cx);
    let detail = json!({
        "namespace": GAME, "name": "Game", "description": "", "tags": null,
        "state": "ready", "user_installed": true
    });
    rig.core.route(Method::Get, GAME_PATH, detail);
    rig.leave_the_row_on_the_page();
    menu.opened().await;
    assert_eq!(menu.labels(), ["Game", "Uninstall…"]);
    menu.pick("Uninstall…", rig.cx);
    rig.core.wait_call(Method::Post, UNINSTALL_GAME).await;
}

#[gpui::test]
fn a_card_held_over_the_empty_library_lands_at_its_end(cx: &mut TestAppContext) {
    let rig = Rig::new(NEW, "New", cx);
    rig.app.read_with(rig.cx, |app, _| {
        catalog(app, &[]);
        app.services.library.edit(|tree| tree.remove_folder("f"));
    });
    rig.cx.run_until_parked();
    let (from, over) = (at(CARD, 0.5, rig.cx), at("sidebar.empty", 0.5, rig.cx));
    carry(from, over, rig.cx);
    let mark = super::hand::mark_in(&rig.sidebar, rig.cx);
    assert_eq!(mark, Some(quiver_state::sidebar::DropMark::AfterTheRows));
    let_go(point(px(-10.0), px(-10.0)), rig.cx);
    assert!(is_at_rest(&rig.sidebar, rig.cx));
}
