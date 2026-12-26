use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ElementId, FontWeight, SharedString, Window};
use quiver_theme::FontFamily;

use crate::fields::input::Input;
use crate::fields::input_look::InputLook;
use crate::fields::number_editing::{ChangeFn, NumberEditing};
use crate::fields::number_text::Bounds;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::ids::child_id;
use crate::text::words::words;

const HINT_TEXT: f32 = 11.0;
const HINT_GAP: f32 = 10.0;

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
            NumberEditing::new(value, window, cx)
        });
        let input = editing.update(cx, |editing, cx| {
            editing.dressed(value, bounds, self.on_change, window, cx)
        });
        let hint = self.hint.map(|hint| {
            div()
                .text_size(px(HINT_TEXT))
                .font_family(FontFamily::Mono.family())
                .font_weight(FontWeight::MEDIUM)
                .text_color(muted)
                .child(words(hint))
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
