use crate::downloads::CardJob;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TileBadgeKind {
    Running,
    NeedsAttention,
    Updating,
    Stopping,
    Uninstalling,
    Installing,
    Working,
    Update,
    Installed,
    NotInstalled,
    Job(CardJob),
    Custom(String),
}
