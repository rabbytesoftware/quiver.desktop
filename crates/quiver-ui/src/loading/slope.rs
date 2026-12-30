use gpui::{linear_color_stop, linear_gradient, Background, Bounds, Hsla, Pixels};

const TO_THE_RIGHT: f32 = 90.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Slope {
    pub clear: Pixels,
    pub bright: Pixels,
}

impl Slope {
    pub(super) fn within(
        &self,
        strip: Bounds<Pixels>,
    ) -> Option<Bounds<Pixels>> {
        let left = self.clear.min(self.bright).max(strip.left());
        let right = self.clear.max(self.bright).min(strip.right());
        if right <= left {
            return None;
        }
        let mut seen = strip;
        seen.origin.x = left;
        seen.size.width = right - left;
        Some(seen)
    }

    pub(super) fn paint_on(
        &self,
        seen: Bounds<Pixels>,
        highlight: Hsla,
    ) -> Background {
        let share = |x: Pixels| (x - seen.left()) / seen.size.width;
        let (clear, bright) = (
            linear_color_stop(highlight.opacity(0.0), share(self.clear)),
            linear_color_stop(highlight, share(self.bright)),
        );
        let [first, last] = match self.clear < self.bright {
            true => [clear, bright],
            false => [bright, clear],
        };
        linear_gradient(TO_THE_RIGHT, first, last)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size, white};

    use super::*;

    const RISING: Slope = Slope {
        clear: px(100.0),
        bright: px(200.0),
    };

    fn strip(
        left: f32,
        width: f32,
    ) -> Bounds<Pixels> {
        Bounds::new(point(px(left), px(10.0)), size(px(width), px(8.0)))
    }

    #[test]
    fn a_slope_is_cut_to_its_strip() {
        assert_eq!(RISING.within(strip(150.0, 100.0)), Some(strip(150.0, 50.0)));
        assert_eq!(RISING.within(strip(0.0, 400.0)), Some(strip(100.0, 100.0)));
        assert_eq!(RISING.within(strip(200.0, 40.0)), None);
    }

    #[test]
    fn a_cut_slope_keeps_its_steepness() {
        let whole = |first: f32, last: f32| {
            linear_gradient(
                TO_THE_RIGHT,
                linear_color_stop(white().opacity(0.0), first),
                linear_color_stop(white(), last),
            )
        };
        assert_eq!(
            RISING.paint_on(strip(100.0, 100.0), white()),
            whole(0.0, 1.0)
        );
        assert_eq!(
            RISING.paint_on(strip(150.0, 50.0), white()),
            whole(-1.0, 1.0)
        );
    }

    #[test]
    fn a_falling_slope_begins_bright() {
        let falling = Slope {
            clear: px(200.0),
            bright: px(100.0),
        };
        let wanted = linear_gradient(
            TO_THE_RIGHT,
            linear_color_stop(white(), 0.0),
            linear_color_stop(white().opacity(0.0), 1.0),
        );
        assert_eq!(falling.paint_on(strip(100.0, 100.0), white()), wanted);
    }
}
