use gpui::{Bounds, Pixels};

pub(crate) const THUMB_WIDTH: f32 = 6.0;
const STEPS_IN_A_PAGE: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SliderScale {
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

impl Default for SliderScale {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            step: 1.0,
        }
    }
}

impl SliderScale {
    pub(crate) fn fraction(
        self,
        value: f32,
    ) -> f32 {
        if self.max <= self.min {
            return 0.0;
        }
        ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }

    pub(crate) fn value_at(
        self,
        x: Pixels,
        track: Bounds<Pixels>,
    ) -> f32 {
        let travel = travel(track).max(1.0);
        let along = f32::from(x - track.origin.x) - THUMB_WIDTH / 2.0;
        let fraction = (along / travel).clamp(0.0, 1.0);
        self.snapped(self.min + fraction * (self.max - self.min))
    }

    pub(crate) fn after_key(
        self,
        key: &str,
        value: f32,
    ) -> Option<f32> {
        let page = self.step * STEPS_IN_A_PAGE;
        let next = match key {
            "right" | "up" => value + self.step,
            "left" | "down" => value - self.step,
            "pageup" => value + page,
            "pagedown" => value - page,
            "home" => self.min,
            "end" => self.max,
            _ => return None,
        };
        Some(self.snapped(next))
    }

    fn snapped(
        self,
        value: f32,
    ) -> f32 {
        if self.step <= 0.0 {
            return value.clamp(self.min, self.max);
        }
        let steps = ((value - self.min) / self.step).round();
        (self.min + steps * self.step).clamp(self.min, self.max)
    }
}

pub(crate) fn travel(track: Bounds<Pixels>) -> f32 {
    (f32::from(track.size.width) - THUMB_WIDTH).max(0.0)
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    const SCALE: SliderScale = SliderScale {
        min: 20.0,
        max: 60.0,
        step: 5.0,
    };

    #[test]
    fn a_value_has_its_share_of_the_track_and_stays_on_it() {
        let shares = [0.0, 20.0, 30.0, 60.0, 90.0].map(|value| SCALE.fraction(value));
        assert_eq!(shares, [0.0, 0.0, 0.25, 1.0, 1.0]);
        let empty = SliderScale { max: 20.0, ..SCALE };
        assert_eq!(empty.fraction(20.0), 0.0);
    }

    #[test]
    fn the_place_pressed_gives_the_nearest_step() {
        let track = Bounds::new(point(px(100.0), px(0.0)), size(px(86.0), px(20.0)));
        assert_eq!(travel(track), 80.0);
        let values = [0.0, 103.0, 124.0, 127.0, 183.0, 500.0].map(|x| SCALE.value_at(px(x), track));
        assert_eq!(values, [20.0, 20.0, 30.0, 30.0, 60.0, 60.0]);
    }

    #[test]
    fn a_key_moves_by_a_step_a_page_or_to_an_end() {
        let cases = [
            ("right", Some(45.0)),
            ("up", Some(45.0)),
            ("left", Some(35.0)),
            ("down", Some(35.0)),
            ("pageup", Some(60.0)),
            ("pagedown", Some(20.0)),
            ("home", Some(20.0)),
            ("end", Some(60.0)),
            ("a", None),
        ];
        for (key, wanted) in cases {
            assert_eq!(SCALE.after_key(key, 40.0), wanted, "{key}");
        }
    }

    #[test]
    fn a_scale_without_steps_keeps_the_exact_value() {
        let smooth = SliderScale { step: 0.0, ..SCALE };
        assert_eq!(
            [12.5, 33.3, 99.0].map(|value| smooth.snapped(value)),
            [20.0, 33.3, 60.0]
        );
    }
}
