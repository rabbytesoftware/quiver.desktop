mod parts;
mod reading;
pub mod session;

use std::rc::Rc;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{div, px, Context, Entity, Window};
use quiver_state::dto::config::ConfigDisplayRow;
use quiver_state::search::{ForGroup, ResultsModel, SearchPath, Selection, SortKey, DEFAULT_SORT};
use quiver_ui::{InputEvent, InputState};

use self::session::SearchSession;
use crate::bridge::{follow_store, observe_store};
use crate::model::{AppModel, Route};
use crate::views::grid_page::{back_link, page};
use crate::views::listing::follow_listing;

const SCREEN: &str = "search";
const FILTERS_WIDTH: f32 = 190.0;
const BESIDE: f32 = 32.0;
const BELOW_THE_WAY_BACK: f32 = 16.0;

pub struct SearchView {
    app: Entity<AppModel>,
    route: Route,
    path: SearchPath,
    session: Arc<SearchSession>,
    host: String,
    sort: SortKey,
    selection: Selection,
    results: Rc<ResultsModel>,
    apps: ForGroup,
    app_filter: Entity<InputState>,
    app_field_words: String,
    is_inspector_open: bool,
    running_settings: Option<Vec<ConfigDisplayRow>>,
}

impl SearchView {
    pub fn new(
        app: Entity<AppModel>,
        path: SearchPath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let session = session::session(cx);
        let services = app.read(cx).services.clone();
        follow_store(cx, session.store.store(), Self::answered);
        follow_store(cx, services.arrows.store(), Self::refresh);
        observe_store(cx, services.downloads.store());
        follow_store(cx, services.host.store(), Self::follow_the_host);
        follow_listing(cx, &app, Self::refresh);
        let app_filter = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe(&app_filter, Self::app_filter_changed).detach();
        let mut view = Self {
            app,
            route: Route::results(path.clone()),
            path,
            session,
            host: services.host.id(),
            sort: DEFAULT_SORT,
            selection: Selection::default(),
            results: Rc::default(),
            apps: ForGroup::default(),
            app_filter,
            app_field_words: String::new(),
            is_inspector_open: false,
            running_settings: None,
        };
        view.ask(cx);
        view.refresh(cx);
        view.show_art(cx);
        view
    }

    fn app_filter_changed(
        &mut self,
        _: Entity<InputState>,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.open_first_app(cx),
            _ => self.refresh(cx),
        }
    }

    fn select(
        &mut self,
        selection: Selection,
        cx: &mut Context<Self>,
    ) {
        self.selection = selection;
        self.refresh(cx);
        cx.notify();
    }

    fn sort_by(
        &mut self,
        sort: SortKey,
        cx: &mut Context<Self>,
    ) {
        self.sort = sort;
        self.refresh(cx);
        cx.notify();
    }
}

impl Render for SearchView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.name_app_field(window, cx);
        let shown = div()
            .flex_1()
            .min_w_0()
            .child(parts::top(self, cx))
            .child(parts::results(self, cx))
            .children(parts::sources(self, cx));
        let filters = div().flex_none().w(px(FILTERS_WIDTH));
        let columns = div()
            .mt(px(BELOW_THE_WAY_BACK))
            .flex()
            .items_start()
            .gap(px(BESIDE))
            .child(filters.child(parts::filters(self, cx)))
            .child(shown);
        let body = div().child(back_link(SCREEN, &self.app, cx)).child(columns);
        let sheet = page(SCREEN, &self.app, body, cx);
        div()
            .size_full()
            .child(sheet)
            .children(parts::inspector(self, cx))
    }
}

#[cfg(test)]
mod tests;
