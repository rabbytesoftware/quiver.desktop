use gpui::prelude::*;
use gpui::{
    div, px, relative, white, AnyElement, App, ElementId, FontWeight, Hsla, SharedString, Window,
};
use quiver_theme::Radius;

use crate::buttons::banner_role::BannerRole;
use crate::buttons::button_tone::ButtonTone;
use crate::progress::share_bar::ShareBar;
use crate::style::active_quiver::ActiveQuiver;
use crate::surfaces::tooltips::tip::Tip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 44.0;
const WIDTH: f32 = 224.0;
const PADDING: f32 = 16.0;
const TEXT: f32 = 14.0;
const LINE: f32 = 1.2;
const STEP_TEXT: f32 = 11.5;
const STEP_OPACITY: f32 = 0.6;

#[derive(IntoElement)]
pub struct ProgressBlock {
    verb: SharedString,
    step: SharedString,
    fraction: f32,
    ink: Hsla,
    tooltip: Option<(ElementId, Tip)>,
    children: Vec<AnyElement>,
}

impl ProgressBlock {
    pub fn new(
        verb: impl Into<SharedString>,
        step: impl Into<SharedString>,
        fraction: f32,
    ) -> Self {
        Self {
            verb: verb.into(),
            step: step.into(),
            fraction,
            ink: white(),
            tooltip: None,
            children: Vec::new(),
        }
    }

    pub fn ink(
        mut self,
        ink: Hsla,
    ) -> Self {
        self.ink = ink;
        self
    }

    pub fn tooltip(
        mut self,
        id: impl Into<ElementId>,
        tip: Tip,
    ) -> Self {
        self.tooltip = Some((id.into(), tip));
        self
    }
}

impl ParentElement for ProgressBlock {
    fn extend(
        &mut self,
        elements: impl IntoIterator<Item = AnyElement>,
    ) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ProgressBlock {
    fn render(
        self,
        _: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let tone = ButtonTone::Banner(BannerRole::Main, self.ink);
        let face = tone.look(&cx.quiver().palette).rest;
        let is_one_line = self.step.is_empty();
        let step = (!is_one_line).then(|| {
            div()
                .debug_selector(|| "progress-step".into())
                .text_size(px(STEP_TEXT))
                .opacity(STEP_OPACITY)
                .child(CutText::new(self.step))
        });
        let verb = div()
            .debug_selector(|| "progress-verb".into())
            .max_w_full()
            .font_weight(FontWeight::SEMIBOLD)
            .child(CutText::new(self.verb));
        let bar = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .child(ShareBar {
                fraction: self.fraction,
                ink: face.text,
            });
        let block = div()
            .debug_selector(|| "progress-block".into())
            .relative()
            .flex()
            .min_w_0()
            .flex_col()
            .justify_center()
            .when(is_one_line, |block| block.items_center())
            .overflow_hidden()
            .w(px(WIDTH))
            .h(px(HEIGHT))
            .px(px(PADDING))
            .rounded(px(Radius::CONTROL))
            .bg(face.background)
            .text_color(face.text)
            .text_size(px(TEXT))
            .line_height(relative(LINE))
            .child(verb)
            .children(step)
            .child(bar)
            .children(self.children);
        match self.tooltip {
            Some((id, tip)) => block.id(id).tip(tip).into_any_element(),
            None => block.into_any_element(),
        }
    }
}
