use gpui::prelude::*;
use gpui::{Context, Div, Entity, Window};
use quiver_state::console::{complete_line, Direction};
use quiver_ui::{InputEvent, InputState};

use super::ConsoleDock;
use crate::menu::{
    CancelCommand, CloseConsole, CompleteCommand, NewerCommand, OlderCommand, CONSOLE,
};

impl ConsoleDock {
    pub(super) fn with_keys(
        &self,
        element: Div,
        cx: &Context<Self>,
    ) -> Div {
        element
            .key_context(CONSOLE)
            .capture_action(cx.listener(Self::copy::<gpui_component::input::Copy>))
            .capture_action(cx.listener(Self::copy::<crate::menu::Copy>))
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::complete))
            .on_action(cx.listener(|dock, _: &OlderCommand, window, cx| {
                dock.step(Direction::Up, window, cx);
            }))
            .on_action(cx.listener(|dock, _: &NewerCommand, window, cx| {
                dock.step(Direction::Down, window, cx);
            }))
    }

    fn close(
        &mut self,
        _: &CloseConsole,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.app
            .update(cx, |model, cx| model.set_console_open(false, cx));
    }

    fn cancel(
        &mut self,
        _: &CancelCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_the_key_for_copying = !cfg!(target_os = "macos");
        if is_the_key_for_copying && self.selected(cx).is_some() {
            return self.copy_the_selection(cx);
        }
        if is_the_key_for_copying && self.has_the_prompt_a_selection(window, cx) {
            return cx.propagate();
        }
        let effects = self.controller.cancel_running();
        if effects.is_empty() {
            return cx.propagate();
        }
        self.run_effects(effects, cx);
    }

    fn step(
        &mut self,
        direction: Direction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.controller.state.step_history(direction);
        let recalled = self.controller.state.draft.clone();
        if recalled != self.input.read(cx).value().as_ref() {
            self.select_nothing(cx);
            self.write(recalled, window, cx);
        }
    }

    fn complete(
        &mut self,
        _: &CompleteCommand,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let typed = self.input.read(cx).value();
        let completed = complete_line(&typed, &self.controller.state.commands).line;
        if completed != typed.as_ref() {
            self.controller.state.set_draft(&completed);
            self.select_nothing(cx);
            self.write(completed, window, cx);
        }
    }

    pub(super) fn write(
        &self,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    pub(super) fn prompt_changed(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.run_line(window, cx),
            InputEvent::Change => self.take_draft(&input.read(cx).value(), cx),
            InputEvent::Focus if !self.controller.state.open => window.blur(),
            InputEvent::Focus | InputEvent::Blur => cx.notify(),
        }
    }

    fn take_draft(
        &mut self,
        typed: &str,
        cx: &mut Context<Self>,
    ) {
        if typed != self.controller.state.draft {
            self.controller.state.set_draft(typed);
            self.select_nothing(cx);
        }
    }
}
