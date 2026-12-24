use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Frame {
    pub(crate) fn is_usable(&self) -> bool {
        let numbers = [self.x, self.y, self.width, self.height];
        numbers.iter().all(|number| number.is_finite()) && self.width > 0.0 && self.height > 0.0
    }

    pub(crate) fn area(&self) -> f64 {
        self.width * self.height
    }

    pub(crate) fn shared_area(
        &self,
        other: &Self,
    ) -> f64 {
        let width = shared_length((self.x, self.width), (other.x, other.width));
        let height = shared_length((self.y, self.height), (other.y, other.height));
        width * height
    }

    pub(crate) fn resized(
        self,
        (width, height): (f64, f64),
    ) -> Self {
        Self {
            width,
            height,
            ..self
        }
    }

    pub(crate) fn centred(
        &self,
        (width, height): (f64, f64),
    ) -> Self {
        Self {
            x: self.x + (self.width - width) / 2.0,
            y: self.y + (self.height - height) / 2.0,
            width,
            height,
        }
    }
}

fn shared_length(
    (start, length): (f64, f64),
    (other_start, other_length): (f64, f64),
) -> f64 {
    let end = (start + length).min(other_start + other_length);
    (end - start.max(other_start)).max(0.0)
}
