#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideTowards {
    Next,
    Previous,
}

impl SlideTowards {
    pub(crate) fn sign(self) -> f32 {
        match self {
            Self::Next => 1.0,
            Self::Previous => -1.0,
        }
    }
}
