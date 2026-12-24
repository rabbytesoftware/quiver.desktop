use std::rc::Rc;

use gpui::prelude::*;
use gpui::{App, Context, Entity, Focusable, KeyDownEvent, Subscription, Window};

use crate::fields::input::{InputEvent, InputState};
use crate::fields::number_text::{read, step_of, written, Bounds};

pub(crate) type ChangeFn = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;

pub(crate) struct NumberEditing {
    input: Entity<InputState>,
    bounds: Bounds,
    on_change: Option<ChangeFn>,
    _committed: Subscription,
}

impl NumberEditing {
    pub(crate) fn new(
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = value.map(written).unwrap_or_default();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
        let committed = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                this.set(this.read(cx), window, cx);
            }
        });
        Self {
            input,
            bounds: Bounds::default(),
            on_change: None,
            _committed: committed,
        }
    }

    fn read(
        &self,
        cx: &App,
    ) -> Option<f64> {
        read(self.input.read(cx).value().as_ref())
    }

    fn set(
        &mut self,
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = value.map(|value| self.bounds.hold(value));
        self.show(value, window, cx);
        if let Some(change) = self.on_change.clone() {
            change(value, window, cx);
        }
    }

    fn show(
        &self,
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = value.map(written).unwrap_or_default();
        if self.input.read(cx).value().as_ref() == text {
            return;
        }
        self.input
            .update(cx, |input, cx| input.set_value(text, window, cx));
    }

    pub(crate) fn dressed(
        &mut self,
        value: Option<f64>,
        bounds: Bounds,
        on_change: Option<ChangeFn>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        self.bounds = bounds;
        self.on_change = on_change;
        self.mirror(value, window, cx);
        self.input.clone()
    }

    fn mirror(
        &self,
        value: Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focus = self.input.read(cx).focus_handle(cx);
        if focus.contains_focused(window, cx) {
            return;
        }
        self.show(value, window, cx);
    }

    pub(crate) fn press(
        &mut self,
        event: &KeyDownEvent,
        step: f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (key, modifiers) = (&event.keystroke.key, event.keystroke.modifiers);
        let Some(delta) = step_of(key, modifiers, step) else {
            return;
        };
        let shown = self.read(cx).unwrap_or_default();
        self.set(Some(shown + delta), window, cx);
        cx.stop_propagation();
    }
}
