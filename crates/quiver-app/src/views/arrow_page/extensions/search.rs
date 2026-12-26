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
        if !self.words.is_empty() {
            self.ask(cx);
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

    pub(super) fn leave_the_other_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let host = self.app.read(cx).services.host.id();
        if self.host == host {
            return;
        }
        self.host = host;
        if let Some(path) = self.path(cx).filter(|_| !self.words.is_empty()) {
            self.session.restart(path.ask());
        }
        self.refresh(cx);
    }

    fn found(
        &self,
        cx: &Context<Self>,
    ) -> ResultsModel {
        let Some(path) = self.path(cx).filter(|_| !self.words.is_empty()) else {
            return ResultsModel::default();
        };
        let app = self.app.read(cx);
        let selection = Selection {
            extension_type: self.kind.clone(),
            ..Selection::default()
        };
        let page = SearchPage {
            path: &path,
            state: &self.session.store.snapshot(),
            library: &app.services.arrows.entries(),
            show_self_components: app.show_self_components,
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
        let page = Route::results(path);
        self.app.update(cx, |app, cx| app.navigate(page, cx));
    }
}
