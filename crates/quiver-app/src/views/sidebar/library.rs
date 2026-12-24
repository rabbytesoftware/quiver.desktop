use gpui::{Context, ScrollHandle};
use quiver_state::sidebar::{build_list, ListInput, SidebarList};

use crate::model::AppModel;

#[derive(Default)]
pub(super) struct Library {
    pub list: SidebarList,
    pub scroll: ScrollHandle,
    shows_own_arrows: bool,
}

impl Library {
    pub(super) fn read(
        &mut self,
        app: &AppModel,
    ) {
        let (catalog, arrows) = app.services.arrows.with_status();
        self.shows_own_arrows = app.show_self_components;
        self.list = app.services.library.store().read(|tree| {
            build_list(&ListInput {
                arrows: &arrows,
                tree,
                catalog,
                show_self_components: app.show_self_components,
            })
        });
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
        self.library.read(self.app.read(cx));
        cx.notify();
    }
}
