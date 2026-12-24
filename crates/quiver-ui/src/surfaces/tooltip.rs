use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    anchored, canvas, div, point, px, AnyView, App, Bounds, Context, Corner, Div, FontWeight,
    Pixels, SharedString, Stateful, Window,
};
use quiver_theme::{FontFamily, Radius};

use crate::style::elevation;
use crate::style::theme::ActiveQuiver;

const ABOVE: f32 = 6.0;
const MAX_WIDTH: f32 = 260.0;
const TEXT: f32 = 12.5;
const LINE: f32 = 1.45 * TEXT;
const PADDING_X: f32 = 11.0;
const PADDING_Y: f32 = 9.0;
const WINDOW_MARGIN: f32 = 4.0;

type Anchor = Rc<Cell<Option<Bounds<Pixels>>>>;

pub struct TooltipPopup {
    text: SharedString,
    anchor: Option<Bounds<Pixels>>,
}

impl Render for TooltipPopup {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let popup = div()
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

pub struct Tip {
    text: SharedString,
    anchor: Anchor,
}

pub fn tooltip(text: impl Into<SharedString>) -> Tip {
    Tip {
        text: text.into(),
        anchor: Rc::default(),
    }
}

impl Tip {
    pub(crate) fn probe(&self) -> impl IntoElement {
        let anchor = self.anchor.clone();
        canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    pub(crate) fn builder(self) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
        let Tip { text, anchor } = self;
        move |_, cx| {
            let anchor = anchor.get();
            let text = text.clone();
            cx.new(|_| TooltipPopup { text, anchor }).into()
        }
    }
}

pub trait TipExt: Sized {
    fn tip(
        self,
        tip: Tip,
    ) -> Self;
}

impl TipExt for Stateful<Div> {
    fn tip(
        self,
        tip: Tip,
    ) -> Self {
        self.child(tip.probe()).tooltip(tip.builder())
    }
}
