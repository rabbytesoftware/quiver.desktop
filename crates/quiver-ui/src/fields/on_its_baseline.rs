use gpui::prelude::*;
use gpui::{div, px, Div, Window};

const HALF_A_PIXEL: f32 = 0.5;

pub(crate) fn on_its_baseline(
    editor: impl IntoElement,
    window: &Window,
) -> Div {
    let lower = px(HALF_A_PIXEL / window.scale_factor());
    div().relative().top(lower).child(editor)
}
