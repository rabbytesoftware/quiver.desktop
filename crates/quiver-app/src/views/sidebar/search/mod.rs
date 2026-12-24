mod search_field;
#[cfg(test)]
mod tests;

use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, Context, Div, Entity, Task, Window};
use quiver_state::search::{
    resolve_namespace, AppInField, NamespaceTarget, PathStep, SearchPath, TargetKind,
    LOCAL_DEBOUNCE_MS,
};
use quiver_state::sidebar::{Overview, OverviewEvent};
use quiver_state::tile::{hue_for, initial_of};
use quiver_ui::{ArrowIcon, InputEvent, InputState, PathPart, SearchInput};

use self::search_field::path_at;
use super::Sidebar;
use crate::bridge::spawn_action;
use crate::model::Route;
use crate::views::search::session::session;

pub(super) use self::search_field::SearchField;

const MARGIN_X: f32 = 8.0;
const MARGIN_Y: f32 = 6.0;
const APP_ICON: f32 = 14.0;
const APP_ICON_RADIUS: f32 = 3.0;
const FIELD: &str = "sidebar.search";
const CLEAR: &str = "sidebar.search.clear";

pub(super) fn search(
    sidebar: &Sidebar,
    cx: &Context<Sidebar>,
) -> Div {
    let field = &sidebar.search;
    let app = field.path.app.as_ref().map(app_part);
    let (clearing, leaving, escaping) = (cx.entity(), cx.entity(), cx.entity());
    let hint = field.path.placeholder();
    let still_hint = hint
        .filter(|_| sidebar.is_resting(cx))
        .map(|key| sidebar.app.read(cx).t(key).into());
    let input = SearchInput::new(FIELD, &field.input)
        .still(still_hint)
        .path(app.into_iter().collect())
        .probes(FIELD, CLEAR)
        .on_clear(move |window, cx| {
            clearing.update(cx, |sidebar, cx| sidebar.clear_search(window, cx));
        })
        .on_backspace_when_empty(move |_, cx| {
            leaving.update(cx, |sidebar, cx| {
                sidebar.take_step(sidebar.search.path.after_backspace_at_start(), cx);
            });
        })
        .on_escape(move |window, cx| {
            escaping.update(cx, |sidebar, cx| sidebar.escape_search(window, cx));
        });
    div()
        .flex_none()
        .px(px(MARGIN_X))
        .pt(px(MARGIN_Y))
        .pb(px(MARGIN_Y))
        .child(input)
}

fn app_part(app: &AppInField) -> PathPart {
    let hue = f32::from(hue_for(&app.namespace));
    let icon = ArrowIcon::new(initial_of(&app.name), hue)
        .picture(app.icon.clone().map(Into::into))
        .size(APP_ICON)
        .radius(APP_ICON_RADIUS);
    PathPart::new(icon, app.name.clone())
}

impl Sidebar {
    pub(super) fn follow_route(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let (route, overview) = (app.route().clone(), app.overview);
        let turned = self.search.turned_to(overview);
        if turned == Some(Overview::Open) && !self.hosts.is_reached_by_key(window) {
            self.focus_search(window, cx);
        }
        if !self.search.is_left_behind_by(&route) {
            return match turned {
                Some(Overview::Closed) => self.empty_search(window, cx),
                Some(Overview::Open) | None => {}
            };
        }
        self.search.waiting = None;
        self.search.path = path_at(&route, &self.search.path);
        self.write_search(window, cx);
    }

    fn write_search(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = &self.search.path;
        let hint = path.placeholder().map(|key| self.app.read(cx).t(key));
        self.search.input.update(cx, |input, cx| {
            input.set_placeholder(hint.unwrap_or_default(), window, cx);
            if input.value().as_ref() != path.words {
                input.set_value(path.words.clone(), window, cx);
            }
        });
    }

    fn hear_search(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let words = input.read(cx).value().to_string();
                self.typed(&words, cx);
            }
            InputEvent::PressEnter { .. } => self.submit_search(cx),
            InputEvent::Focus | InputEvent::Blur => {}
        }
    }

    fn typed(
        &mut self,
        words: &str,
        cx: &mut Context<Self>,
    ) {
        if words == self.search.path.words {
            return;
        }
        let step = self.search.path.after_typing(words);
        self.search.path.words = words.to_owned();
        cx.notify();
        self.search.waiting = (step != PathStep::Stay).then(|| Self::step_after_a_pause(step, cx));
    }

    fn step_after_a_pause(
        step: PathStep,
        cx: &Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |sidebar, cx| {
            let pause = Duration::from_millis(LOCAL_DEBOUNCE_MS);
            cx.background_executor().timer(pause).await;
            let taken = sidebar.update(cx, |sidebar, cx| sidebar.take_step(step, cx));
            if taken.is_err() {
                log::debug!("the sidebar closed before the search took its step");
            }
        })
    }

    fn submit_search(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.search.waiting = None;
        let path = self.search.path.clone();
        if !path.names_a_place() {
            return self.finish_search(&path, None, cx);
        }
        let app = self.app.read(cx);
        let (api, handle, words) = (
            app.services.api.clone(),
            app.handle().clone(),
            path.words.clone(),
        );
        let named = async move { resolve_namespace(api.as_ref(), &words).await };
        spawn_action(cx, &handle, named, move |sidebar: &mut Self, place, cx| {
            if sidebar.search.path != path {
                return;
            }
            let place = place.unwrap_or_else(|error| {
                let reason = error.without_what_core_said();
                log::warn!("could not look {} up: {reason}", path.words);
                None
            });
            sidebar.finish_search(&path, place, cx);
        });
    }

    fn finish_search(
        &mut self,
        path: &SearchPath,
        place: Option<NamespaceTarget>,
        cx: &mut Context<Self>,
    ) {
        let step = path.after_enter(place);
        if matches!(step, PathStep::Results(_)) {
            session(cx).request_submit(&path.words);
        }
        self.take_step(step, cx);
    }

    fn clear_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let step = self.search.path.after_clear();
        self.empty_search(window, cx);
        self.focus_search(window, cx);
        self.take_step(step, cx);
    }

    fn escape_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.empty_search(window, cx);
        self.app
            .update(cx, |app, cx| app.turn_overview(OverviewEvent::Escape, cx));
    }

    fn empty_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.search.waiting = None;
        self.search.path.words.clear();
        self.write_search(window, cx);
        cx.notify();
    }

    fn focus_search(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = self.search.input.clone();
        input.update(cx, |input, cx| input.focus(window, cx));
    }

    fn take_step(
        &mut self,
        step: PathStep,
        cx: &mut Context<Self>,
    ) {
        let (route, stays_on_results) = match step {
            PathStep::Stay => return,
            PathStep::Discover => (Route::Home, false),
            PathStep::Results(path) => (Route::results(path), true),
            PathStep::Open(place) => (route_to(place), false),
        };
        self.app.update(cx, |app, cx| {
            match stays_on_results && app.route().is_results() {
                true => app.replace(route, cx),
                false => app.navigate(route, cx),
            }
        });
    }
}

fn route_to(place: NamespaceTarget) -> Route {
    match place.kind {
        TargetKind::Arrow => Route::arrow(place.namespace),
        TargetKind::Collection => Route::Collection {
            id: place.namespace,
        },
    }
}
