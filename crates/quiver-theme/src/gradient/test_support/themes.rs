use serde_json::json;

use crate::gradient::presets::{pages, Preset};
use crate::gradient::rgb::Rgba;
use crate::gradient::space_theme::SpaceTheme;

pub(crate) fn theme(
    dots: &[[u8; 3]],
    opacity: f64,
) -> SpaceTheme {
    let dots: Vec<_> = dots.iter().copied().map(stored_dot).collect();
    let stored = json!({"field": {"dots": dots}, "opacity": opacity});
    serde_json::from_value(stored).expect("a stored theme")
}

fn stored_dot(color: [u8; 3]) -> serde_json::Value {
    json!({"at": {"x": 0.0, "y": 0.0}, "color": color})
}

pub(crate) fn near(
    color: Rgba,
    channels: [f64; 3],
    alpha: f64,
) -> bool {
    let off = color
        .channels()
        .into_iter()
        .zip(channels)
        .any(|(a, b)| (a - b).abs() > 0.01);
    !off && (color.alpha() - alpha).abs() < 0.001
}

pub(crate) fn blended(
    preset: &Preset,
    opacity: f64,
) -> SpaceTheme {
    let mut theme = SpaceTheme::default();
    theme.field_mut().apply(preset);
    theme.set_opacity(opacity);
    theme
}

pub(crate) fn every_preset(opacities: [f64; 3]) -> impl Iterator<Item = SpaceTheme> {
    let presets = pages().iter().flatten();
    presets.flat_map(move |preset| opacities.map(|opacity| blended(preset, opacity)))
}
