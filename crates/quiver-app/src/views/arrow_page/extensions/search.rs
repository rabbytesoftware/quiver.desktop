use std::rc::Rc;

use gpui::Context;
use quiver_state::arrow_details::page::{ExtensionShelf, ShelfInput};
use quiver_state::namespace::bare_namespace;
use quiver_state::search::{
    AppInField, ResultsModel, SearchPage, SearchPath, Selection, DEFAULT_SORT,
};
use quiver_state::store::CatalogStatus;

use super::Extensions;
use crate::model::Route;

impl Extensions {
    fn path(
        &self,
        cx: &Context<Self>,
    ) -> Option<SearchPath> {
        let detail = self.arrow.read(cx).detail()?;
        let app = AppInField {
            namespace: bare_namespace(&detail.namespace).into(),
            name: detail.name.clone(),
            icon: detail.media.icon.clone(),
            accepts: detail.accepts.clone(),
        };
        Some(SearchPath::in_app(app, &self.words))
    }

    pub(super) fn look_for(
        &mut self,
        words: String,
        cx: &mut Context<Self>,
    ) {
        if self.words == words {
            return;
        }
        self.words = words;
        match self.words.is_empty() {
            true => self.session.let_go(),
            false => self.ask(cx),
        }
        self.refresh(cx);
    }

    fn ask(
        &self,
        cx: &Context<Self>,
    ) {
        let Some(path) = self.path(cx) else {
            return;
        };
        if self.app.read(cx).demo {
            return crate::demo::search::seed(&self.session.store, &path.ask());
        }
        self.session.show(path.ask());
    }

    fn ask_the_host_in_use(
        &mut self,
        cx: &Context<Self>,
    ) {
        let host = self.app.read(cx).services.host.id();
        let is_searching = !self.words.is_empty();
        let is_unread = is_searching && self.path(cx).is_none();
        if self.host == host || is_unread {
            return;
        }
        self.host = host;
        self.kind = None;
        if is_searching {
            self.ask(cx);
        }
    }

    pub(super) fn follow_the_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let path = self.path(cx).filter(|_| self.session.has_failed());
        if let Some(path) = path.filter(|_| !self.words.is_empty()) {
            self.session.restart(path.ask());
        }
        self.follow_the_arrow(cx);
    }

    pub(super) fn follow_the_arrow(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.ask_the_host_in_use(cx);
        self.refresh(cx);
    }

    fn found(
        &self,
        cx: &Context<Self>,
    ) -> ResultsModel {
        let app = self.app.read(cx);
        let is_asked = !self.words.is_empty() && self.host == app.services.host.id();
        let Some(path) = self.path(cx).filter(|_| is_asked) else {
            return ResultsModel::default();
        };
        let selection = Selection {
            extension_type: self.kind.clone(),
            ..Selection::default()
        };
        let only_for = app.lists_only_for();
        let page = SearchPage {
            path: &path,
            state: &self.session.store.snapshot(),
            library: &app.services.arrows.entries(),
            show_self_components: app.show_self_components,
            only_for: only_for.as_deref(),
            selection: &selection,
            sort: DEFAULT_SORT,
        };
        page.results()
    }

    pub(super) fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let found = self.found(cx);
        let arrow = self.arrow.read(cx);
        let (Some(detail), Some(page)) = (arrow.detail(), arrow.page()) else {
            return;
        };
        let library = self.app.read(cx).services.arrows.catalog();
        let input = ShelfInput {
            app: &detail.namespace,
            name: &detail.name,
            accepts: &detail.accepts,
            is_library_read: library == CatalogStatus::Ready,
            section: &page.extensions,
            words: &self.words,
            kind: self.kind.as_deref(),
            found: &found,
        };
        let shelf = ExtensionShelf::of(&input, &self.app.read(cx).translator);
        if *self.shelf == shelf {
            return;
        }
        self.shelf = Rc::new(shelf);
        cx.notify();
    }

    pub(super) fn open_in_search(
        &self,
        cx: &mut Context<Self>,
    ) {
        let Some(path) = self.path(cx) else {
            return;
        };
        self.session.cancel_pass();
        let page = Route::results(path);
        self.app.update(cx, |app, cx| app.navigate(page, cx));
    }
}
