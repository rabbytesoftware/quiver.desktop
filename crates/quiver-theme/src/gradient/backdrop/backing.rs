use crate::gradient::space_theme::{MAX_OPACITY, MIN_OPACITY};

const TRANSLUCENT_FLOOR: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backing {
    Translucent,
    Untinted,
    Opaque,
}

impl Backing {
    pub const fn is_see_through(self) -> bool {
        match self {
            Self::Translucent | Self::Untinted => true,
            Self::Opaque => false,
        }
    }

    pub fn opacity_floor(self) -> f64 {
        if self.is_see_through() {
            return TRANSLUCENT_FLOOR;
        }
        MIN_OPACITY
    }

    pub fn opacity_ceiling(self) -> f64 {
        MAX_OPACITY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_see_through_window_starts_its_opacity_higher() {
        assert!(
            (Backing::Translucent.opacity_floor() - 0.3).abs() < 1e-9,
            "translucent"
        );
        assert!(
            (Backing::Opaque.opacity_floor() - 0.25).abs() < 1e-9,
            "opaque"
        );
        for backing in [Backing::Translucent, Backing::Untinted, Backing::Opaque] {
            assert!((backing.opacity_ceiling() - 0.8).abs() < 1e-9, "ceiling");
        }
    }
}
