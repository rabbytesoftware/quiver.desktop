use gpui::{Context, ScrollHandle};
use quiver_state::sidebar::{HostLists, ListState, SidebarList};

use crate::model::AppModel;

#[derive(Default)]
pub(super) struct Library {
    pub list: SidebarList,
    pub scroll: ScrollHandle,
    pub open_arrow: Option<String>,
    pub is_still: bool,
    host: String,
    shows_own_arrows: bool,
}

impl Library {
    pub(super) fn of(
        host: &str,
        app: &AppModel,
    ) -> Self {
        let mut library = Self {
            host: host.to_owned(),
            ..Self::default()
        };
        library.read(app);
        library
    }

    pub(super) fn host(&self) -> &str {
        &self.host
    }

    pub(super) fn state(&self) -> ListState {
        match self.is_still {
            true => ListState::Still,
            false => ListState::InUse,
        }
    }

    pub(super) fn read(
        &mut self,
        app: &AppModel,
    ) {
        let services = &app.services;
        let lists = HostLists {
            library: &services.library,
            arrows: &services.arrows,
            cache: &services.cache,
            status: services.status.status(),
            show_self_components: app.show_self_components,
        };
        self.shows_own_arrows = app.show_self_components;
        self.is_still = !services.library.is_of(&self.host);
        self.list = lists.list_of(&self.host);
        self.follow_page(app);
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
        self.land_what_came(cx);
        self.library.read(self.app.read(cx));
        self.follow_new_rows(cx);
        cx.notify();
    }
}
