#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Stage {
    #[default]
    NotSent,
    Sent,
    Replaced,
}
