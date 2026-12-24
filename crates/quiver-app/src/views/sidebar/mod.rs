mod footer;
mod header;
mod library;
mod menus;
mod parts;
#[cfg(test)]
mod testing;
mod tree;

use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, App, Context, Entity, Render, Subscription, Task, Window};
use quiver_state::search::{
    commit_target, needs_namespace_lookup, resolve_namespace, submit_action, CommitTarget,
    NamespaceTarget, SubmitAction, TargetKind,
};
use quiver_ui::{ActiveQuiver, InputEvent, InputState};

use self::library::Library;
use self::menus::MenuSubject;
use self::tree::FolderNaming;
use crate::bridge::{follow_store, observe_store, spawn_action};
use crate::model::{AppModel, Route};
use crate::views::menus::AsksForMenu;

pub struct Sidebar {
    pub(super) app: Entity<AppModel>,
    pub(super) search: Entity<InputState>,
    library: Library,
    naming: Option<FolderNaming>,
    menu_open_on: Option<MenuSubject>,
    reading_menu: Option<Task<()>>,
    debounce: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Sidebar {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search Arrows"));
        let services = app.read(cx).services.clone();
        follow_store(cx, services.arrows.store(), Self::read_library);
        follow_store(cx, services.library.store(), Self::read_library);
        observe_store(cx, services.status.store());
        observe_store(cx, services.connections.store());
        let core_versions = app.read(cx).core_versions.clone();
        observe_store(cx, &core_versions);
        let subscriptions = vec![
            cx.observe_in(&app, window, Self::route_changed),
            cx.subscribe_in(&search, window, Self::search_event),
        ];
        let mut library = Library::default();
        library.read(app.read(cx));
        Self {
            app,
            search,
            library,
            naming: None,
            menu_open_on: None,
            reading_menu: None,
            debounce: None,
            _subscriptions: subscriptions,
        }
    }

    fn route_changed(
        &mut self,
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Route::Search { query } = app.read(cx).route().clone() {
            if self.search.read(cx).value().as_ref() != query {
                self.search
                    .update(cx, |input, cx| input.set_value(query, window, cx));
            }
        }
        if self.library.is_out_of_date(self.app.read(cx)) {
            self.read_library(cx);
        }
        cx.notify();
    }

    fn showing_results(
        &self,
        cx: &App,
    ) -> bool {
        matches!(self.app.read(cx).route(), Route::Search { .. })
    }

    fn commit(
        &mut self,
        target: CommitTarget,
        cx: &mut Context<Self>,
    ) {
        let (route, replace) = match target {
            CommitTarget::Home { replace } => (Route::Home, replace),
            CommitTarget::Results { query, replace } => (Route::Search { query }, replace),
        };
        self.app.update(cx, |app, cx| {
            if replace {
                app.replace(route, cx);
            } else {
                app.navigate(route, cx);
            }
        });
    }

    fn submit(
        &mut self,
        text: &str,
        resolved: Option<NamespaceTarget>,
        cx: &mut Context<Self>,
    ) {
        match submit_action(text, resolved, self.showing_results(cx)) {
            SubmitAction::GoTo(target) => {
                let route = match target.kind {
                    TargetKind::Arrow => Route::arrow(target.namespace),
                    TargetKind::Collection => Route::Collection {
                        id: target.namespace,
                    },
                };
                self.app.update(cx, |app, cx| app.navigate(route, cx));
            }
            SubmitAction::Search {
                request_submit,
                then,
            } => {
                if let Some(query) = request_submit {
                    crate::views::search::session::session(cx).request_submit(&query);
                }
                self.commit(then, cx);
            }
        }
        cx.notify();
    }

    fn search_event(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = input.read(cx).value().to_string();
        match event {
            InputEvent::Change => {
                if text.ends_with(['\n', '\r']) {
                    return;
                }
                if text.is_empty() && !self.showing_results(cx) {
                    return;
                }
                let target = commit_target(&text, self.showing_results(cx));
                self.debounce = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(
                            quiver_state::search::LOCAL_DEBOUNCE_MS,
                        ))
                        .await;
                    this.update(cx, |this, cx| this.commit(target, cx)).ok();
                }));
            }
            InputEvent::PressEnter { .. } => {
                self.debounce = None;
                if !needs_namespace_lookup(&text) {
                    self.submit(&text, None, cx);
                    return;
                }
                let (api, handle) = {
                    let app = self.app.read(cx);
                    (app.services.api.clone(), app.handle().clone())
                };
                let draft = text.clone();
                spawn_action(
                    cx,
                    &handle,
                    async move { resolve_namespace(api.as_ref(), &draft).await.ok().flatten() },
                    move |this: &mut Sidebar, resolved, cx| this.submit(&text, resolved, cx),
                );
            }
            _ => {}
        }
        cx.notify();
    }
}

impl Render for Sidebar {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let ink = cx.quiver().palette.sidebar_foreground;
        let view = cx.entity();
        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .text_color(ink)
            .on_menu(move |window, cx| {
                view.update(cx, |sidebar, cx| sidebar.open_sidebar_menu(window, cx));
            })
            .child(header::header(self, cx))
            .child(parts::search_and_tabs(self, cx))
            .child(tree::tree(self, window, cx))
            .child(footer::footer(self, cx))
    }
}
