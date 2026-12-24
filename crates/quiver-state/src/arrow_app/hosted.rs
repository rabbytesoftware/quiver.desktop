#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hosted {
    Starting,
    Running,
    Open,
}
