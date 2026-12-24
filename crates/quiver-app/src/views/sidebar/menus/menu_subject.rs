#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::views::sidebar) enum MenuSubject {
    Sidebar,
    Host,
    Folder(String),
    Arrow(String),
}
