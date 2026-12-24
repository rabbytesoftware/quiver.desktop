use std::ops::Range;

use gpui::prelude::*;
use gpui::{div, px, white, App, Div, ElementId, Hsla, Rgba, Window};

use crate::motion::glide::glided;
use crate::motion::pace::Pace;
use crate::pictures::dot_pattern::DotPattern;
use crate::progress::bar_numbers::BarNumbers;
use crate::progress::numbers_row::NumbersRow;
use crate::progress::split::Split;
use crate::progress::sweep::swept;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::ids::child_id;
use crate::text::tabular::Tabular;

const HEIGHT: f32 = 52.0;
const DOT_PITCH: f32 = 4.0;
const DOT_WASH: f32 = 0.2;
const FILLED_DOT_WASH: f32 = 0.34;
const PADDING: f32 = 16.0;
const PAUSED_SATURATION: f32 = 0.3;
const PAUSED_BRIGHTNESS: f32 = 0.78;
const LUMINANCE: [f32; 3] = [0.213, 0.715, 0.072];
const PACE: Pace = Pace::spring(500);

#[derive(IntoElement)]
pub struct DotBar {
    id: ElementId,
    width: f32,
    fraction: Option<f32>,
    numbers: BarNumbers,
    is_paused: bool,
}

impl DotBar {
    pub fn new(
        id: impl Into<ElementId>,
        width: f32,
        numbers: BarNumbers,
    ) -> Self {
        Self {
            id: id.into(),
            width,
            fraction: None,
            numbers,
            is_paused: false,
        }
    }

    pub fn reached(
        mut self,
        fraction: Option<f32>,
    ) -> Self {
        self.fraction = fraction;
        self
    }

    pub fn paused(
        mut self,
        is_paused: bool,
    ) -> Self {
        self.is_paused = is_paused;
        self
    }

    fn reach(
        &self,
        window: &mut Window,
        cx: &mut App,
    ) -> Range<f32> {
        match (self.fraction, self.is_paused) {
            (Some(reached), _) => 0.0..glided(self.id.clone(), reached, PACE, window, cx),
            (None, true) => 0.0..0.0,
            (None, false) => swept(child_id(&self.id, "sweep"), window, cx),
        }
    }

    fn numbers(
        &self,
        ink: Hsla,
    ) -> Div {
        layer().px(px(PADDING)).tabular_numbers().child(NumbersRow {
            numbers: self.numbers.clone(),
            room: self.width - 2.0 * PADDING,
            ink,
        })
    }
}

impl RenderOnce for DotBar {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let reach = self.reach(window, cx);
        let (fill, dots) = match self.is_paused {
            true => (dulled(palette.tint), dulled(white())),
            false => (palette.tint, white()),
        };
        let filled = layer()
            .bg(fill)
            .child(DotPattern::Progress.in_color(dots.opacity(FILLED_DOT_WASH)))
            .child(self.numbers(palette.tint_foreground));
        let empty = layer()
            .child(DotPattern::Progress.in_color(palette.foreground.opacity(DOT_WASH)))
            .child(self.numbers(palette.foreground));
        let selector = self.id.to_string();
        div()
            .debug_selector(move || selector)
            .relative()
            .flex_none()
            .w(px(self.width))
            .h(px(HEIGHT))
            .border_b_1()
            .border_color(palette.line)
            .child(Split::new(filled, empty, reach, DOT_PITCH))
    }
}

fn layer() -> Div {
    div().absolute().top_0().left_0().size_full()
}

fn dulled(color: Hsla) -> Hsla {
    let color = Rgba::from(color);
    let channels = [color.r, color.g, color.b];
    let grey: f32 = channels
        .iter()
        .zip(LUMINANCE)
        .map(|(channel, share)| channel * share)
        .sum();
    let [r, g, b] =
        channels.map(|channel| (grey + (channel - grey) * PAUSED_SATURATION) * PAUSED_BRIGHTNESS);
    Rgba {
        r,
        g,
        b,
        a: color.a,
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paused_bar_keeps_its_brightness_order_and_loses_its_colour() {
        let dulled_white = Rgba::from(dulled(white()));
        let wanted = PAUSED_BRIGHTNESS;
        for channel in [dulled_white.r, dulled_white.g, dulled_white.b] {
            assert!((channel - wanted).abs() < 1e-3);
        }
        assert!(dulled(gpui::blue()).s < gpui::blue().s);
    }
}
