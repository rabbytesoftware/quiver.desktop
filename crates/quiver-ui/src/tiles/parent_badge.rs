use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, ElementId, FontWeight, SharedString, Window};
use quiver_theme::{FontFamily, Radius};

use crate::inspect::{probe, Kind};
use crate::pictures::arrow_icon::ArrowIcon;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::pressable::ClickFn;
use crate::surfaces::tooltips::tip::tooltip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 18.0;
const LEFT: f32 = 5.0;
const RIGHT: f32 = 6.0;
const BORDER: f32 = 1.0;
const GAP: f32 = 5.0;
const TEXT: f32 = 10.5;
const SYMBOL: f32 = 11.0;
const SYMBOL_OPACITY: f32 = 0.55;
const PICTURE: f32 = 12.0;

#[derive(IntoElement)]
pub struct ParentBadge {
    id: ElementId,
    name: SharedString,
    icon: ArrowIcon,
    tip: Option<SharedString>,
    on_click: Option<ClickFn>,
}

impl ParentBadge {
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        icon: ArrowIcon,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            icon: icon.size(PICTURE),
            tip: None,
            on_click: None,
        }
    }

    pub fn tip(
        mut self,
        tip: impl Into<SharedString>,
    ) -> Self {
        self.tip = Some(tip.into());
        self
    }

    pub fn on_click(
        mut self,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(act));
        self
    }
}

impl RenderOnce for ParentBadge {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let selector = self.id.to_string();
        let reported = probe(selector.clone(), Kind::Button, self.name.clone(), true, "");
        let symbol = Icon::new(IconName::PuzzlePiece).size(SYMBOL);
        div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(GAP))
            .h(px(HEIGHT))
            .pl(px(LEFT - BORDER))
            .pr(px(RIGHT - BORDER))
            .rounded(px(Radius::BADGE))
            .border_1()
            .border_color(palette.line)
            .text_color(palette.foreground)
            .font_family(FontFamily::Sans.family())
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(TEXT))
            .child(div().flex_none().opacity(SYMBOL_OPACITY).child(symbol))
            .child(self.icon)
            .child(div().min_w_0().child(CutText::new(self.name)))
            .child(reported)
            .when_some(self.tip, |badge, tip| badge.tip(tooltip(tip)))
            .when_some(self.on_click, |badge, act| {
                badge.cursor_pointer().on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    act(event, window, cx);
                })
            })
    }
}
