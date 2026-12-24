mod copying;
mod drag;
mod effects;
mod keys;
mod log_list;
mod opened;
mod place;
mod pressed;
mod prompt;
mod row;
mod selecting;
mod system_time;

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{
    div, AnyWindowHandle, Context, Entity, Focusable, Pixels, Render, Subscription, Task,
    WeakFocusHandle, Window,
};
use quiver_core_client::console::ConsoleExecManager;
use quiver_state::console::{
    letter_at, ConsoleController, ConsoleEffect, Selected, Support, TimerKind,
};
use quiver_state::domain::ConnectionStatus;
use quiver_state::i18n::en::console as words;
use quiver_ui::{ConsolePanel, DrawnLines, InputState};

use crate::bridge::follow_store;
use crate::model::AppModel;
use crate::shell;
use crate::views::screen_probe;

use drag::Drag;
use effects::exec_id;
use log_list::LogList;
use system_time::system_time;

pub struct ConsoleDock {
    app: Entity<AppModel>,
    window: AnyWindowHandle,
    controller: ConsoleController,
    input: Entity<InputState>,
    log: LogList,
    drawn: DrawnLines,
    drag: Option<Drag>,
    shown_selection: Option<Selected>,
    pressed: Option<(u64, Pixels)>,
    running: Arc<ConsoleExecManager>,
    commands: HashMap<u64, Task<()>>,
    streams: HashMap<u64, Task<()>>,
    timers: HashMap<TimerKind, Task<()>>,
    now_ms: Rc<dyn Fn() -> i64>,
    keyboard_before: Option<WeakFocusHandle>,
    _subscriptions: [Subscription; 4],
}

impl ConsoleDock {
    pub fn new(
        app: Entity<AppModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::by_the_clock(app, Rc::new(system_time), window, cx)
    }

    fn by_the_clock(
        app: Entity<AppModel>,
        now_ms: Rc<dyn Fn() -> i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let model = app.read(cx);
        let (services, is_demo) = (model.services.clone(), model.demo);
        let placeholder = model.t(words::PROMPT_PLACEHOLDER);
        follow_store(cx, services.status.store(), Self::sync_connection);
        follow_store(cx, services.connections.store(), Self::sync_connection);
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let subscriptions = [
            cx.subscribe_in(&input, window, Self::prompt_changed),
            cx.observe_in(&input, window, Self::prompt_moved),
            cx.observe_window_activation(window, |dock, window, _| {
                if !window.is_window_active() {
                    dock.let_go();
                }
            }),
            cx.observe_in(&app, window, |dock, _, window, cx| {
                dock.follow_model(window, cx);
            }),
        ];
        let mut dock = Self {
            app,
            window: window.window_handle(),
            controller: ConsoleController::default(),
            input,
            log: LogList::new(),
            drawn: DrawnLines::new(letter_at),
            drag: None,
            shown_selection: None,
            pressed: None,
            running: services.console.clone(),
            commands: HashMap::new(),
            streams: HashMap::new(),
            timers: HashMap::new(),
            now_ms,
            keyboard_before: None,
            _subscriptions: subscriptions,
        };
        dock.sync_connection(cx);
        if is_demo {
            dock.show_the_demo(cx);
        }
        dock
    }

    fn show_the_demo(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.controller.state.support = Support::Supported;
        let entries = crate::demo::console::console_entries();
        self.controller.state.push(entries);
        if std::env::var_os("QUIVER_DEMO_CONSOLE").is_some() {
            self.app
                .update(cx, |model, cx| model.set_console_open(true, cx));
        }
    }

    fn follow_model(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_open = self.app.read(cx).console_open;
        if is_open != self.controller.state.open {
            self.drag = None;
            let effects = self.controller.set_open(is_open);
            self.run_effects(effects, cx);
            self.move_the_keyboard(window, cx);
        }
        self.sync_connection(cx);
        cx.notify();
    }

    fn move_the_keyboard(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.controller.state.open {
            self.keyboard_before = window.focused(cx).map(|had_it| had_it.downgrade());
            return self.input.update(cx, |input, cx| input.focus(window, cx));
        }
        let before = self
            .keyboard_before
            .take()
            .and_then(|had_it| had_it.upgrade());
        if !self.input.read(cx).focus_handle(cx).is_focused(window) {
            return;
        }
        match before {
            Some(had_it) => window.focus(&had_it),
            None => window.blur(),
        }
    }

    fn sync_connection(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let services = &self.app.read(cx).services;
        let host = services.connections.snapshot().active_id;
        let is_ready = services.status.status() == ConnectionStatus::Ready;
        if self.controller.state.connection_id.as_ref() != Some(&host) {
            self.drag = None;
            self.empty_the_prompt(cx);
        }
        let effects = self.controller.sync(&host, is_ready);
        self.run_effects(effects, cx);
    }

    fn empty_the_prompt(
        &self,
        cx: &mut Context<Self>,
    ) {
        let (window, input) = (self.window, self.input.clone());
        cx.defer(move |cx| {
            let emptied = window.update(cx, |_, window, cx| {
                input.update(cx, |input, cx| input.set_value("", window, cx));
            });
            if emptied.is_err() {
                log::debug!("the window closed before the console's prompt was emptied");
            }
        });
    }
}

impl Drop for ConsoleDock {
    fn drop(&mut self) {
        for effect in self.controller.dispose() {
            if let ConsoleEffect::CancelExec { run } = effect {
                self.running.cancel(&exec_id(run));
            }
        }
    }
}

impl Render for ConsoleDock {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if !self.controller.state.open {
            return div();
        }
        let corners = shell::page_card_corners(self.app.read(cx));
        let panel = ConsolePanel::new("console", corners)
            .child(self.log(cx))
            .child(self.prompt(window, cx))
            .child(screen_probe("console"));
        self.with_keys(div(), cx).absolute().inset_0().child(panel)
    }
}

#[cfg(test)]
mod tests;
