#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtensionTab {
    pub kind: Option<String>,
    pub label: String,
    pub count: usize,
}
