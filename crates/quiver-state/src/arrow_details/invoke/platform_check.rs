#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PlatformCheck {
    #[default]
    Ask,
    Accepted,
}
