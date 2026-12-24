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
