#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Glass {
    #[default]
    Drawn,
    Missing,
}

impl Glass {
    pub fn now() -> Self {
        #[cfg(windows)]
        return crate::windows::glass_now();
        #[cfg(not(windows))]
        Self::Drawn
    }
}
