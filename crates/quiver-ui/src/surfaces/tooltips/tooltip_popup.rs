use gpui::prelude::*;
use gpui::{
    canvas, div, px, AnyElement, AvailableSpace, Bounds, Context, Div, FontWeight, Pixels,
    SharedString, Window,
};
use quiver_theme::{FontFamily, Radius};

use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::style::palette::Palette;
use crate::surfaces::edge::Edge;
use crate::surfaces::tooltips::tooltip_origin::tooltip_origin;
use crate::text::words::words;

const MAX_WIDTH: f32 = 260.0;
const TEXT: f32 = 12.5;
const LINE: f32 = 1.45 * TEXT;
const PADDING_X: f32 = 11.0;
const PADDING_Y: f32 = 9.0;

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
        let popup = popup(self.text.clone(), &cx.quiver().palette);
        match self.anchor {
            Some(anchor) => placed(popup.into_any_element(), anchor),
            None => popup.into_any_element(),
        }
    }
}

fn popup(
    text: SharedString,
    palette: &Palette,
) -> Div {
    div()
        .debug_selector(|| "tooltip".into())
        .relative()
        .flex_none()
        .max_w(px(MAX_WIDTH))
        .px(px(PADDING_X))
        .py(px(PADDING_Y))
        .rounded(px(Radius::POPOVER))
        .bg(palette.card)
        .shadow(elevation::popover())
        .child(Edge::around(palette.line, Radius::POPOVER))
        .text_color(palette.foreground)
        .font_family(FontFamily::Sans.family())
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(TEXT))
        .line_height(px(LINE))
        .child(words(text))
}

fn placed(
    mut popup: AnyElement,
    anchor: Bounds<Pixels>,
) -> AnyElement {
    let place = move |_: Bounds<Pixels>, window: &mut Window, cx: &mut gpui::App| {
        let size = popup.layout_as_root(AvailableSpace::min_size(), window, cx);
        let origin = tooltip_origin(anchor, size, window.viewport_size());
        popup.prepaint_at(origin, window, cx);
        popup
    };
    canvas(place, |_, mut popup, window, cx| popup.paint(window, cx)).into_any_element()
}
