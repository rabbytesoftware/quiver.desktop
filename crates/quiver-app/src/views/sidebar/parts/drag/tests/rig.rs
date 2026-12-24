use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use quiver_state::core_api::{FakeCoreApi, Method};
use quiver_state::domain::{ArrowState, RuntimeUpdate, LOCAL_CONNECTION_ID};
use quiver_state::library::merging::{CatalogUpdate, LibraryRead};
use quiver_state::library::tree::TreeNode;
use quiver_ui::{ArrowIcon, ToastKind};
use serde_json::json;

use super::card_beside::{CardBeside, CARD, PAGE};
use super::hand::{at, carry, is_at_rest, let_go};
use crate::model::AppModel;
use crate::views::carried_arrow::CarriedArrow;
use crate::views::sidebar::testing::record;
use crate::views::sidebar::Sidebar;
use crate::views::starting::testing::{core_app, keep, GAME, GAME_PATH};
use crate::window::testing::rooted;

pub const ROW_OF_GAME: &str = "sidebar.row.github.com/acme/game@stable";

pub struct Rig<'a> {
    pub app: Entity<AppModel>,
    pub core: FakeCoreApi,
    pub sidebar: Entity<Sidebar>,
    pub cx: &'a mut VisualTestContext,
}

pub fn catalog(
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
    pub async fn new(
        arrow: &'static str,
        name: &'static str,
        cx: &'a mut TestAppContext,
    ) -> Self {
        Self::with_a_card_of(LOCAL_CONNECTION_ID, arrow, name, cx).await
    }

    pub async fn with_a_card_of(
        host: &str,
        arrow: &'static str,
        name: &'static str,
        cx: &'a mut TestAppContext,
    ) -> Self {
        let carried = CarriedArrow::new(host, arrow, name, ArrowIcon::new("G", 0.0));
        let (app, core) = core_app(cx).await;
        app.update(cx, |app, _| {
            app.demo = false;
            app.services.library.enter(LOCAL_CONNECTION_ID);
            catalog(app, &[GAME]);
            app.services.library.edit(|tree| tree.add_folder("f", "F"));
        });
        let model = app.clone();
        let (beside, cx) = rooted(cx, move |window, cx| CardBeside {
            sidebar: cx.new(|cx| Sidebar::new(model.clone(), window, cx)),
            carried,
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

    pub fn drop_card_at(
        &mut self,
        row: &'static str,
    ) {
        let (from, to) = (at(CARD, 0.5, self.cx), at(row, 0.5, self.cx));
        carry(from, to, self.cx);
        let_go(to, self.cx);
    }

    pub fn lists(
        &mut self,
        rows: &[(&str, Option<&str>)],
    ) {
        self.app.read_with(self.cx, |app, _| {
            keep(app, rows);
            let services = &app.services;
            let (status, arrows) = services.arrows.with_status();
            services.library.follow(&CatalogUpdate {
                host: LOCAL_CONNECTION_ID,
                status,
                arrows: &arrows,
                replaced: &[],
                read: LibraryRead::Complete(&[]),
            });
        });
        self.cx.run_until_parked();
    }

    pub fn leave_the_row_on_the_page(&mut self) {
        self.leave_on_the_page(ROW_OF_GAME);
    }

    pub fn leave_on_the_page(
        &mut self,
        row: &'static str,
    ) {
        let (from, to) = (at(row, 0.5, self.cx), at(PAGE, 0.5, self.cx));
        carry(from, to, self.cx);
        let_go(to, self.cx);
        assert!(is_at_rest(&self.sidebar, self.cx));
    }

    pub fn nodes(&self) -> Vec<TreeNode> {
        self.app.read_with(self.cx, |app, _| {
            app.services.library.store().snapshot().nodes
        })
    }

    pub fn toast(&self) -> Option<String> {
        self.app.read_with(self.cx, |app, _| {
            let (kind, line) = app.toast()?;
            assert_eq!(kind, ToastKind::Success);
            Some(line.to_string())
        })
    }
}

impl Rig<'_> {
    pub fn is_ready(&self) {
        let detail = json!({
            "namespace": GAME, "name": "Game", "description": "", "tags": null,
            "state": "ready", "user_installed": true
        });
        self.core.route(Method::Get, GAME_PATH, detail);
        self.turns(ArrowState::Ready);
    }

    pub fn turns(
        &self,
        state: ArrowState,
    ) {
        self.app.read_with(self.cx, |app, _| {
            app.services.arrows.apply_runtime_update(RuntimeUpdate {
                namespace: GAME.into(),
                state,
                ..RuntimeUpdate::default()
            });
        });
    }
}
