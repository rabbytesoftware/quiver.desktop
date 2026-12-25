use gpui::{px, Pixels, ShapedLine, Window};

pub(super) fn baseline_of(
    line: &ShapedLine,
    line_height: Pixels,
) -> Pixels {
    (line_height - line.ascent - line.descent) / 2.0 + line.ascent
}

pub(super) fn down_to_the_nearest_pixel(
    baseline: Pixels,
    window: &Window,
) -> Pixels {
    px(lost_below(f32::from(baseline) * window.scale_factor()) / window.scale_factor())
}

fn lost_below(baseline: f32) -> f32 {
    let nearest = baseline.round();
    match nearest > baseline {
        true => nearest - baseline,
        false => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_baseline_that_would_be_drawn_too_high_moves() {
        for (baseline, wanted) in [(12.7, 0.3), (12.5, 0.5), (12.4, 0.0), (13.0, 0.0)] {
            let found = lost_below(baseline);
            assert!((found - wanted).abs() < 1e-3, "{baseline}: {found}");
        }
    }
}
