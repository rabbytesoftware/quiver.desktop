use std::rc::Rc;

use gpui::Context;
use quiver_state::queries::arrow::fetch_arrow_detail;
use quiver_state::search::{art_of, types_of, ForGroup, ResultsModel, SearchPage, Selection};

use super::SearchView;
use crate::bridge::spawn_action;

impl SearchView {
    pub(super) fn ask(
        &self,
        cx: &mut Context<Self>,
    ) {
        self.search(cx);
        let library = self.app.read(cx).services.arrows.entries();
        if types_of(&self.path, &library).is_empty() {
            self.read_the_types(cx);
        }
    }

    fn search(
        &self,
        cx: &Context<Self>,
    ) {
        if self.app.read(cx).demo {
            crate::demo::search::seed(&self.session.store, &self.path.ask());
            return;
        }
        self.session.show(self.path.ask());
        self.session.take_submit(&self.path.words);
    }

    pub(super) fn follow_the_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        cx.notify();
        let host = self.app.read(cx).services.host.id();
        if self.host != host {
            return self.begin_on(host, cx);
        }
        if self.session.has_failed() {
            self.session.restart(self.path.ask());
        }
    }

    fn begin_on(
        &mut self,
        host: String,
        cx: &mut Context<Self>,
    ) {
        self.host = host;
        self.selection = Selection::default();
        if let Some(app) = &mut self.path.app {
            app.accepts.clear();
        }
        self.search(cx);
        self.read_the_types(cx);
        self.refresh(cx);
    }

    pub(super) fn answered(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.session.take_submit(&self.path.words);
        self.refresh(cx);
    }

    pub(super) fn refresh(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let (results, apps) = self.read(cx);
        if *self.results == results && self.apps == apps {
            return;
        }
        self.results = Rc::new(results);
        self.apps = apps;
        cx.notify();
    }

    fn read(
        &self,
        cx: &Context<Self>,
    ) -> (ResultsModel, ForGroup) {
        let app = self.app.read(cx);
        let state = self.session.store.snapshot();
        let library = app.services.arrows.entries();
        let only_for = app.lists_only_for();
        let page = SearchPage {
            path: &self.path,
            state: &state,
            library: &library,
            show_self_components: app.show_self_components,
            only_for: only_for.as_deref(),
            selection: &self.selection,
            sort: self.sort,
        };
        let results = page.results();
        let apps = page.apps(&results, self.app_filter.read(cx).value().as_ref());
        (results, apps)
    }

    pub(super) fn show_art(
        &self,
        cx: &mut Context<Self>,
    ) {
        let library = self.app.read(cx).services.arrows.entries();
        let Some(art) = art_of(&self.path, &library) else {
            return;
        };
        let page = self.route.clone();
        self.app.update(cx, |app, cx| app.name_art(page, art, cx));
    }

    fn read_the_types(
        &self,
        cx: &mut Context<Self>,
    ) {
        let Some(parent) = &self.path.app else {
            return;
        };
        let app = self.app.read(cx);
        if app.demo {
            return;
        }
        let (api, handle) = (app.services.api.clone(), app.handle().clone());
        let namespace = parent.namespace.clone();
        let read = async move {
            let detail = fetch_arrow_detail(api.as_ref(), &namespace).await;
            detail.inspect_err(|error| {
                let reason = error.without_what_core_said();
                log::warn!("the types of {namespace} are unknown: {reason}");
            })
        };
        let host = self.host.clone();
        spawn_action(cx, &handle, read, move |view: &mut Self, read, cx| {
            if view.host != host {
                return;
            }
            let (Ok(detail), Some(parent)) = (read, &mut view.path.app) else {
                return;
            };
            parent.accepts = detail.accepts;
            view.refresh(cx);
        });
    }
}
