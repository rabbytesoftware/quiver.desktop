use gpui::{Context, ScrollHandle};
use quiver_state::sidebar::{build_list, ListInput, SidebarList};

use super::hosts::Crossing;
use crate::model::AppModel;

#[derive(Default)]
pub(super) struct Library {
    pub list: SidebarList,
    pub scroll: ScrollHandle,
    pub open_arrow: Option<String>,
    host: String,
    shows_own_arrows: bool,
}

impl Library {
    pub(super) fn host(&self) -> &str {
        &self.host
    }

    pub(super) fn read(
        &mut self,
        app: &AppModel,
    ) {
        let (catalog, arrows) = app.services.arrows.with_status();
        self.shows_own_arrows = app.show_self_components;
        self.follow_page(app);
        let library = app.services.library.store();
        self.host = library.read(|tree| tree.host().to_owned());
        self.list = library.read(|tree| {
            build_list(&ListInput {
                arrows: &arrows,
                tree,
                catalog,
                show_self_components: app.show_self_components,
            })
        });
    }

    pub(super) fn follow_page(
        &mut self,
        app: &AppModel,
    ) {
        let page = app.route().arrow_namespace();
        let row = page.and_then(|arrow| app.services.arrows.row_named(arrow));
        self.open_arrow = row.map(|row| row.namespace);
    }

    pub(super) fn is_out_of_date(
        &self,
        app: &AppModel,
    ) -> bool {
        self.shows_own_arrows != app.show_self_components
    }
}

impl super::Sidebar {
    pub(super) fn read_library(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.clone();
        let app = app.read(cx);
        let store = app.services.library.clone();
        let is_same = store.is_of(self.library.host());
        let is_waiting = self
            .hosts
            .crossing
            .as_ref()
            .is_some_and(Crossing::is_waiting);
        if is_same && is_waiting {
            return;
        }
        if is_same {
            self.library.read(app);
            return cx.notify();
        }
        let mut entered = Library::default();
        entered.read(app);
        let left = std::mem::replace(&mut self.library, entered);
        self.arrive(left, cx);
        cx.notify();
    }
}
