use super::PlatformFamily;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformMark {
    pub family: PlatformFamily,
    pub is_host: bool,
}
