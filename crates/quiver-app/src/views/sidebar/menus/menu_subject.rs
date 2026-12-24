#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::views::sidebar) enum MenuSubject {
    Sidebar,
    Folder(String),
    Arrow(String),
}
