use gpui::prelude::*;
use gpui::{div, px, App, Div, FontWeight, Hsla, SharedString, Window};
use quiver_theme::FontFamily;

use crate::progress::bar_numbers::BarNumbers;
use crate::text::cut_text::CutText;
use crate::text::tracked_text::TrackedText;

const GAP: f32 = 20.0;
const TEXT: f32 = 13.0;
const PERCENT_TEXT: f32 = 24.0;
const PERCENT_TRACKING: f32 = -0.05 * PERCENT_TEXT;

#[derive(IntoElement)]
pub(super) struct NumbersRow {
    pub numbers: BarNumbers,
    pub room: f32,
    pub ink: Hsla,
}

fn words(
    text: SharedString,
    ink: Hsla,
) -> TrackedText {
    TrackedText::new(text, TEXT, TEXT, 0.0, ink).weight(FontWeight::SEMIBOLD)
}

fn share(
    percent: SharedString,
    ink: Hsla,
) -> TrackedText {
    TrackedText::new(percent, PERCENT_TEXT, PERCENT_TEXT, PERCENT_TRACKING, ink)
        .weight(FontWeight::SEMIBOLD)
        .family(FontFamily::Display.family())
}

fn whole(text: TrackedText) -> Div {
    div().flex_none().child(text)
}

fn said(
    stage: SharedString,
    kept_end: Option<SharedString>,
    ink: Hsla,
) -> Div {
    if kept_end.is_none() {
        return whole(words(stage, ink));
    }
    div()
        .debug_selector(|| "dot-bar-sentence".into())
        .min_w_0()
        .text_color(ink)
        .text_size(px(TEXT))
        .line_height(px(TEXT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(CutText::new(stage).keeping_end(kept_end))
}

fn width_of(
    numbers: &BarNumbers,
    ink: Hsla,
    window: &Window,
) -> f32 {
    let BarNumbers {
        percent,
        stage,
        kept_end: _,
        step,
        speed,
        time_left,
        size,
    } = numbers.clone();
    let texts = [step, speed, time_left, size.clone()];
    let texts = texts.into_iter().flatten().chain([stage]);
    let texts = texts.map(|text| words(text, ink));
    let widths: Vec<f32> = texts
        .chain(percent.map(|percent| share(percent, ink)))
        .map(|text| f32::from(text.drawn_width(window)))
        .collect();
    let between = widths.len() - 1 + usize::from(size.is_some());
    widths.iter().sum::<f32>() + between as f32 * GAP
}

impl RenderOnce for NumbersRow {
    fn render(
        self,
        window: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        let ink = self.ink;
        let width_of = |numbers: &BarNumbers| width_of(numbers, ink, window);
        let BarNumbers {
            percent,
            stage,
            kept_end,
            step,
            speed,
            time_left,
            size,
        } = self.numbers.that_fit(self.room, width_of);
        let percent = percent
            .map(|percent| whole(share(percent, ink)).debug_selector(|| "dot-bar-percent".into()));
        let moving = [speed, time_left].into_iter().flatten();
        let size = size.map(|size| [div().flex_1(), whole(words(size, ink))]);
        div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(GAP))
            .children(percent)
            .child(said(stage, kept_end, ink))
            .children(step.map(|step| words(step, ink)))
            .children(moving.map(|text| whole(words(text, ink))))
            .children(size.into_iter().flatten())
    }
}
