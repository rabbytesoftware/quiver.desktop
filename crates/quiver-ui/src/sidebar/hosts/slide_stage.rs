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
