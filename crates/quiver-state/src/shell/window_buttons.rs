#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowButtons {
    OverTheApp,
    InATitleBar,
}

impl WindowButtons {
    #[cfg(target_os = "macos")]
    pub const HERE: Self = Self::OverTheApp;
    #[cfg(not(target_os = "macos"))]
    pub const HERE: Self = Self::InATitleBar;
}
