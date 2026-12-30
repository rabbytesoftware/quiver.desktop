#[derive(Debug, Default)]
pub(super) enum Wanted {
    #[default]
    Nothing,
    Host(String),
    Removed(String),
    NothingMore,
}
