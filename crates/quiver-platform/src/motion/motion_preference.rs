#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionPreference {
    Full,
    Reduced,
}

impl MotionPreference {
    #[must_use]
    pub fn animated(is_animated: bool) -> Self {
        match is_animated {
            true => Self::Full,
            false => Self::Reduced,
        }
    }
}
