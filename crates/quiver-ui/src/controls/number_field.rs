use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, App, Context, ElementId, Entity, Focusable, FontWeight, KeyDownEvent, SharedString,
    Subscription, Window,
};
use quiver_theme::FontFamily;

use crate::controls::input::{Input, InputEvent, InputLook, InputState};
use crate::controls::number_text::{read, step_of, written, Bounds};
use crate::style::ids::child_id;
use crate::style::theme::ActiveQuiver;

const HINT_TEXT: f32 = 11.0;
const HINT_GAP: f32 = 10.0;

type ChangeFn = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;

struct Editing {
    input: Entity<InputState>,
    bounds: Bounds,
    on_change: Option<ChangeFn>,
    _committed: Subscription,
}

impl Editing {
    fn new(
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

    fn press(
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

#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    value: Option<f64>,
    bounds: Bounds,
    step: f64,
    hint: Option<SharedString>,
    is_disabled: bool,
    on_change: Option<ChangeFn>,
}

impl NumberField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            bounds: Bounds::default(),
            step: 1.0,
            hint: None,
            is_disabled: false,
            on_change: None,
        }
    }

    pub fn value(
        mut self,
        value: Option<f64>,
    ) -> Self {
        self.value = value;
        self
    }

    pub fn range(
        mut self,
        min: f64,
        max: f64,
    ) -> Self {
        self.bounds = Bounds {
            min: Some(min),
            max: Some(max),
        };
        self
    }

    pub fn step(
        mut self,
        step: f64,
    ) -> Self {
        self.step = step;
        self
    }

    pub fn hint(
        mut self,
        hint: impl Into<SharedString>,
    ) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn disabled(
        mut self,
        is_disabled: bool,
    ) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn on_change(
        mut self,
        act: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(act));
        self
    }
}

impl RenderOnce for NumberField {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let muted = cx.quiver().palette.muted_foreground;
        let (value, bounds, step) = (self.value, self.bounds, self.step);
        let editing = window.use_keyed_state(child_id(&self.id, "state"), cx, |window, cx| {
            Editing::new(value, window, cx)
        });
        let input = editing.update(cx, |editing, cx| {
            editing.bounds = bounds;
            editing.on_change = self.on_change;
            editing.mirror(value, window, cx);
            editing.input.clone()
        });
        let hint = self.hint.map(|hint| {
            div()
                .text_size(px(HINT_TEXT))
                .font_family(FontFamily::Mono.family())
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted)
                .child(hint)
        });
        div()
            .flex()
            .items_center()
            .gap(px(HINT_GAP))
            .on_key_down(move |event, window, cx| {
                editing.update(cx, |editing, cx| editing.press(event, step, window, cx));
            })
            .children(hint)
            .child(
                Input::new(self.id, &input)
                    .look(InputLook::Setting)
                    .disabled(self.is_disabled),
            )
    }
}
