use gpui::{px, Pixels, ShapedLine, Window};

const INSIDE_THE_PIXEL: f32 = 1.0 / 64.0;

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
        true => nearest - baseline + INSIDE_THE_PIXEL,
        false => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_baseline_that_would_be_drawn_too_high_moves() {
        for (baseline, wanted) in [(12.7, 0.3156), (12.5, 0.5156), (12.4, 0.0), (13.0, 0.0)] {
            let found = lost_below(baseline);
            assert!((found - wanted).abs() < 1e-3, "{baseline}: {found}");
        }
    }

    #[test]
    fn a_moved_baseline_is_drawn_on_the_nearest_pixel_at_every_scale() {
        for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
            let missed = (0..4000).map(|step| 40.0 + step as f32 * 0.137).find(|at| {
                let moved = at + lost_below(at * scale) / scale;
                (moved * scale).floor() != (at * scale).round()
            });
            assert_eq!(missed, None, "at {scale}");
        }
    }
}
