use gpui::prelude::*;
use gpui::{
    div, px, relative, white, AnyElement, App, ElementId, FontWeight, Hsla, Pixels, SharedString,
    TextStyle, Window,
};
use quiver_theme::Radius;

use crate::buttons::banner_role::BannerRole;
use crate::buttons::button_tone::ButtonTone;
use crate::style::active_quiver::ActiveQuiver;
use crate::surfaces::tooltips::tip::Tip;
use crate::surfaces::tooltips::tip_ext::TipExt;
use crate::text::cut_text::CutText;

const HEIGHT: f32 = 44.0;
const WIDTH: f32 = 180.0;
const WIDTH_WITH_INFO: f32 = 224.0;
const PADDING: f32 = 16.0;
const TEXT: f32 = 14.0;
const LINE: f32 = 1.2;
const STEP_TEXT: f32 = 11.5;
const STEP_OPACITY: f32 = 0.6;
const BAR_HEIGHT: f32 = 3.0;
const TRACK_OPACITY: f32 = 0.18;

#[derive(IntoElement)]
pub struct ProgressBlock {
    verb: SharedString,
    kept_end: Option<SharedString>,
    step: SharedString,
    fraction: f32,
    ink: Hsla,
    width: f32,
    height: f32,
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
            kept_end: None,
            step: step.into(),
            fraction,
            ink: white(),
            width: WIDTH,
            height: HEIGHT,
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

    pub fn height(
        mut self,
        height: f32,
    ) -> Self {
        self.height = height;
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

    pub fn keeping_end(
        mut self,
        end: Option<String>,
    ) -> Self {
        self.kept_end = end.map(Into::into);
        self
    }

    pub fn over_the_info_button(mut self) -> Self {
        self.width = WIDTH_WITH_INFO;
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

fn widest(
    width: f32,
    sentence: &CutText,
    window: &Window,
) -> Pixels {
    let look = TextStyle {
        font_size: px(TEXT).into(),
        font_weight: FontWeight::SEMIBOLD,
        ..window.text_style()
    };
    let around = px(2.0 * PADDING);
    px(width).max(sentence.whole_width(&look, window) + around)
}

impl RenderOnce for ProgressBlock {
    fn render(
        self,
        window: &mut Window,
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
        let is_a_sentence = self.kept_end.is_some();
        let sentence = CutText::new(self.verb).keeping_end(self.kept_end);
        let widest = widest(self.width, &sentence, window);
        let verb = div()
            .debug_selector(|| "progress-verb".into())
            .max_w_full()
            .font_weight(FontWeight::SEMIBOLD)
            .child(sentence);
        let bar = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(BAR_HEIGHT))
            .bg(face.text.opacity(TRACK_OPACITY))
            .child(
                div()
                    .debug_selector(|| "progress-done".into())
                    .h_full()
                    .w(relative(self.fraction))
                    .bg(face.text),
            );
        let block = div()
            .debug_selector(|| "progress-block".into())
            .relative()
            .flex()
            .flex_none()
            .when(is_a_sentence, |block| block.flex_grow().max_w(widest))
            .flex_col()
            .justify_center()
            .when(is_one_line, |block| block.items_center())
            .overflow_hidden()
            .w(px(self.width))
            .h(px(self.height))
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
