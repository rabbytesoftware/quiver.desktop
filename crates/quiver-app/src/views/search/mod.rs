mod parts;
pub mod session;

use std::sync::Arc;

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Entity, Window};
use quiver_state::library::rows::row_named;
use quiver_state::search::{
    build_results, AppPage, ResultsInput, ResultsModel, SearchPath, Selection, SortKey,
    DEFAULT_SORT,
};
use quiver_state::theme::{NamedArt, PageArt};
use quiver_ui::{InputEvent, InputState};

use self::session::SearchSession;
use crate::bridge::observe_store;
use crate::model::{AppModel, Route};
use crate::views::grid_page::{back_link, content_width, page};

const SCREEN: &str = "search";
const FILTERS_WIDTH: f32 = 190.0;
const BESIDE: f32 = 32.0;
const BELOW_THE_WAY_BACK: f32 = 16.0;

pub struct SearchView {
    app: Entity<AppModel>,
    path: SearchPath,
    session: Arc<SearchSession>,
    sort: SortKey,
    selection: Selection,
    app_filter: Entity<InputState>,
    app_field_words: String,
    is_inspector_open: bool,
    running_settings: Option<Vec<(String, String)>>,
}

impl SearchView {
    pub fn new(
        app: Entity<AppModel>,
        path: SearchPath,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let session = session::session(cx);
        observe_store(cx, session.store.store());
        let services = app.read(cx).services.clone();
        observe_store(cx, services.arrows.store());
        observe_store(cx, services.host.store());
        let app_filter = cx.new(|cx| InputState::new(window, cx));
        cx.subscribe(&app_filter, Self::app_filter_changed).detach();
        let view = Self {
            app,
            path,
            session,
            sort: DEFAULT_SORT,
            selection: Selection::default(),
            app_filter,
            app_field_words: String::new(),
            is_inspector_open: false,
            running_settings: None,
        };
        view.ask(cx);
        view.show_art(cx);
        view
    }

    fn ask(
        &self,
        cx: &mut Context<Self>,
    ) {
        if self.app.read(cx).demo {
            crate::demo::search::seed(&self.session.store, &self.path.words);
            return;
        }
        self.session.show(self.path.ask());
        self.session.take_submit(&self.path.words);
        let mut changes = self.session.store.store().subscribe();
        let (session, words) = (self.session.clone(), self.path.words.clone());
        cx.spawn(async move |_, _| {
            while changes.changed().await.is_ok() {
                session.take_submit(&words);
            }
        })
        .detach();
    }

    fn show_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let Some(parent) = &self.path.app else {
            return;
        };
        let library = self.app.read(cx).services.arrows.entries();
        let kept = row_named(&library, &parent.namespace);
        let art = NamedArt::Shown(PageArt {
            namespace: parent.namespace.clone(),
            banner: kept.and_then(|row| row.banner.clone()),
            icon: kept.map_or_else(|| parent.icon.clone(), |row| row.icon.clone()),
        });
        let page = Route::results(self.path.clone());
        self.app.update(cx, |app, cx| app.name_art(page, art, cx));
    }

    fn app_filter_changed(
        &mut self,
        _: Entity<InputState>,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.open_first_app(cx),
            _ => cx.notify(),
        }
    }

    fn results(
        &self,
        cx: &Context<Self>,
    ) -> ResultsModel {
        let state = self.session.store.snapshot();
        let ask = self.path.ask();
        let is_current = state.query == ask.words && state.extends == ask.extends;
        let app = self.app.read(cx);
        let library = app.services.arrows.entries();
        let parent = self.path.app.as_ref();
        let accepts = parent
            .and_then(|parent| row_named(&library, &parent.namespace))
            .map(|row| row.accepts.clone())
            .unwrap_or_default();
        let app_page = parent.map(|parent| AppPage {
            namespace: &parent.namespace,
            accepts: &accepts,
        });
        let answered = |entries| match is_current {
            true => entries,
            false => &[][..],
        };
        build_results(&ResultsInput {
            query: &self.path.words,
            app_page: app_page.as_ref(),
            library: &library,
            phase: state.phase,
            local: answered(&state.local),
            streamed: answered(&state.streamed),
            summary: state.summary.as_ref().filter(|_| is_current),
            local_error: state.local_error,
            pass_failed: state.pass_failed,
            show_self_components: app.show_self_components,
            selection: &self.selection,
            sort: self.sort,
        })
    }
}

impl Render for SearchView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let model = self.results(cx);
        self.name_app_field(&model, window, cx);
        let room = content_width(self.app.read(cx), window) - FILTERS_WIDTH - BESIDE;
        let filters = parts::filters(self, &model, cx);
        let shown = div()
            .flex_1()
            .min_w_0()
            .child(parts::top(self, &model, cx))
            .child(parts::results(self, &model, room, cx))
            .children(parts::sources(self, &model, cx));
        let body: Div = div().child(back_link(SCREEN, &self.app, cx)).child(
            div()
                .mt(px(BELOW_THE_WAY_BACK))
                .flex()
                .items_start()
                .gap(px(BESIDE))
                .child(div().flex_none().w(px(FILTERS_WIDTH)).child(filters))
                .child(shown),
        );
        let sheet = page(SCREEN, &self.app, body, cx);
        div()
            .size_full()
            .child(sheet)
            .children(parts::inspector(self, cx))
    }
}

#[cfg(test)]
mod tests;
