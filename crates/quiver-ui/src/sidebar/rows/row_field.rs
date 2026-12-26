use gpui::prelude::*;
use gpui::{div, px, App, Entity, FontWeight, SharedString, Window};
use gpui_component::input::Input as Editor;

use crate::fields::input::InputState;
use crate::fields::on_its_baseline::on_its_baseline;
use crate::inspect::{probe, Kind};

const TEXT: f32 = 13.0;

#[derive(IntoElement)]
pub struct RowField {
    id: SharedString,
    label: SharedString,
    state: Entity<InputState>,
}

impl RowField {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        state: &Entity<InputState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
        }
    }
}

impl RenderOnce for RowField {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let value = self.state.read(cx).value();
        let editor = Editor::new(&self.state)
            .appearance(false)
            .bordered(false)
            .focus_bordered(false)
            .px_0()
            .text_size(px(TEXT));
        div()
            .relative()
            .w_full()
            .min_w_0()
            .font_weight(FontWeight::MEDIUM)
            .child(on_its_baseline(editor, window))
            .child(probe(self.id, Kind::Input, self.label, true, value))
    }
}
