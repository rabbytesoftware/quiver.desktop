#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TileBadgeKind {
    Running,
    NeedsAttention,
    Updating,
    Stopping,
    Uninstalling,
    Installing,
    Update,
    Installed,
    NotInstalled,
    Custom(String),
}
