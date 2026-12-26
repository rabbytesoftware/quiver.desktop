use serde::{Deserialize, Serialize};

use super::Size;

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

    pub(crate) fn size(&self) -> Size {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    pub(crate) fn area(&self) -> f64 {
        self.width * self.height
    }

    pub(crate) fn shared_with(
        &self,
        other: &Self,
    ) -> Self {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let right = (self.x + self.width).min(other.x + other.width);
        let bottom = (self.y + self.height).min(other.y + other.height);
        Self {
            x,
            y,
            width: (right - x).max(0.0),
            height: (bottom - y).max(0.0),
        }
    }

    pub(crate) fn resized(
        self,
        size: Size,
    ) -> Self {
        Self {
            width: size.width,
            height: size.height,
            ..self
        }
    }

    pub(crate) fn moved_into(
        self,
        room: &Self,
    ) -> Self {
        Self {
            x: self.x.min(room.x + room.width - self.width).max(room.x),
            y: self.y.min(room.y + room.height - self.height).max(room.y),
            ..self
        }
    }

    pub(crate) fn centred(
        &self,
        size: Size,
    ) -> Self {
        let centred = Self {
            x: self.x + (self.width - size.width) / 2.0,
            y: self.y + (self.height - size.height) / 2.0,
            width: size.width,
            height: size.height,
        };
        centred.moved_into(self)
    }
}
