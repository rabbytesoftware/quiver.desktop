#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SlideStage {
    Held(f32),
    Going,
    Returning,
}

impl SlideStage {
    pub(crate) fn held(self) -> Option<f32> {
        match self {
            Self::Held(progress) => Some(progress),
            Self::Going | Self::Returning => None,
        }
    }

    pub(crate) fn rest(self) -> f32 {
        match self {
            Self::Going => 1.0,
            Self::Held(_) | Self::Returning => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_slide_stays_under_the_fingers_and_a_free_one_goes_to_its_rest() {
        for (stage, held, rest) in [
            (SlideStage::Held(0.4), Some(0.4), 0.0),
            (SlideStage::Going, None, 1.0),
            (SlideStage::Returning, None, 0.0),
        ] {
            assert_eq!((stage.held(), stage.rest()), (held, rest), "{stage:?}");
        }
    }
}
