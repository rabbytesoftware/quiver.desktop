#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct UnsavedFile {
    pub name: Option<String>,
    pub line: String,
}
