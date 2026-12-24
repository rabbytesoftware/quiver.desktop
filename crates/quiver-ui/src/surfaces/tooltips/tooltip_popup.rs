use gpui::prelude::*;
use gpui::{
    anchored, div, point, px, Bounds, Context, Corner, FontWeight, Pixels, SharedString, Window,
};
use quiver_theme::{FontFamily, Radius};

use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;

const ABOVE: f32 = 6.0;
const MAX_WIDTH: f32 = 260.0;
const TEXT: f32 = 12.5;
const LINE: f32 = 1.45 * TEXT;
const PADDING_X: f32 = 11.0;
const PADDING_Y: f32 = 9.0;
const WINDOW_MARGIN: f32 = 4.0;

pub struct TooltipPopup {
    pub(crate) text: SharedString,
    pub(crate) anchor: Option<Bounds<Pixels>>,
}

impl Render for TooltipPopup {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let popup = div()
            .debug_selector(|| "tooltip".into())
            .flex_none()
            .max_w(px(MAX_WIDTH))
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .rounded(px(Radius::POPOVER))
            .bg(palette.card)
            .shadow(elevation::popover(palette.line))
            .text_color(palette.foreground)
            .font_family(FontFamily::Sans.family())
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .child(self.text.clone());
        let Some(anchor) = self.anchor else {
            return popup.into_any_element();
        };
        anchored()
            .position_mode(gpui::AnchoredPositionMode::Window)
            .position(point(anchor.left(), anchor.top() - px(ABOVE)))
            .anchor(Corner::BottomLeft)
            .snap_to_window_with_margin(px(WINDOW_MARGIN))
            .child(popup)
            .into_any_element()
    }
}
