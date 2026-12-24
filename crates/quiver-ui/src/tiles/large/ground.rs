use gpui::prelude::*;
use gpui::{div, linear_color_stop, linear_gradient, px, relative, white, Div};
use quiver_theme::art::{Side, Surface};
use quiver_theme::Color;

use crate::pictures::dot_pattern::DotPattern;
use crate::style::palette::{hsla, Palette};
use crate::tiles::large::large_card_fit::LargeCardFit;

const DOT_OPACITY: f32 = 0.14;

pub(super) fn ground(
    surface: Option<&Surface>,
    is_drawn: bool,
    fit: LargeCardFit,
    corner: f32,
    palette: &Palette,
) -> Div {
    let whole = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded_t(px(corner))
        .bg(palette.block);
    let colored = match surface {
        Some(surface) => colored(whole, surface, fit, corner),
        None => whole,
    };
    colored.children(is_drawn.then(dots))
}

fn dots() -> Div {
    let ink = white().opacity(DOT_OPACITY);
    div()
        .debug_selector(|| "large-ground-dots".into())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .child(DotPattern::Art.in_color(ink))
}

fn colored(
    whole: Div,
    surface: &Surface,
    fit: LargeCardFit,
    corner: f32,
) -> Div {
    if fit.is_stacked {
        return whole.bg(hsla(surface.bottom()));
    }
    match surface.side() {
        Side::Flat(color) => whole.bg(hsla(color)),
        Side::Gradient(samples) => whole.bg(hsla(samples[0])).children(bands(&samples, corner)),
    }
}

fn bands(
    samples: &[Color],
    corner: f32,
) -> Vec<Div> {
    let steps = samples.len().saturating_sub(1).max(1) as f32;
    let pairs = samples.windows(2).enumerate();
    pairs
        .map(|(index, pair)| {
            let shade = linear_gradient(
                180.0,
                linear_color_stop(hsla(pair[0]), 0.0),
                linear_color_stop(hsla(pair[1]), 1.0),
            );
            div()
                .absolute()
                .left_0()
                .w_full()
                .top(relative(index as f32 / steps))
                .h(relative(1.0 / steps))
                .when(index == 0, |band| band.rounded_t(px(corner)))
                .bg(shade)
        })
        .collect()
}
