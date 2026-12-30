use gpui::{px, Pixels, ShapedLine, Window};

const INSIDE_THE_PIXEL: f32 = 1.0 / 64.0;

pub(super) fn baseline_of(
    line: &ShapedLine,
    line_height: Pixels,
) -> Pixels {
    px(above_the_baseline(
        f32::from(line.ascent),
        f32::from(line.descent),
        f32::from(line_height),
    ))
}

fn above_the_baseline(
    ascent: f32,
    descent: f32,
    line_height: f32,
) -> f32 {
    let (ascent, descent) = (ascent.round(), descent.round());
    ((line_height - ascent - descent) / 2.0).floor() + ascent
}

pub(super) fn shift_to_its_baseline(
    line: &ShapedLine,
    line_height: Pixels,
    top: Pixels,
    window: &Window,
) -> Pixels {
    let drawn_by_gpui = (line_height - line.ascent - line.descent) / 2.0 + line.ascent;
    let baseline = baseline_of(line, line_height);
    let down = down_to_the_nearest_pixel(top + baseline, window);
    baseline + down - drawn_by_gpui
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
    fn a_line_has_its_baseline_where_the_design_puts_it() {
        for (ascent, descent, line, wanted) in [
            (12.59, 3.136, 16.0, 13.0),
            (11.62, 2.89, 16.2, 12.0),
            (10.2, 3.0, 12.0, 9.0),
            (10.71, 3.15, 13.0, 10.0),
            (43.3, 12.85, 44.0, 37.0),
        ] {
            let found = above_the_baseline(ascent, descent, line);
            assert_eq!(found, wanted, "{ascent} {descent} {line}");
        }
    }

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
