#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtLook {
    Card,
    Banner,
}

impl ArtLook {
    pub(crate) fn share_of_banner(self) -> f32 {
        match self {
            Self::Card => 0.0,
            Self::Banner => 1.0,
        }
    }
}
