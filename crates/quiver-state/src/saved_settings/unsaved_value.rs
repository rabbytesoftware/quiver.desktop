#[derive(Clone, PartialEq, Eq)]
pub(super) struct UnsavedValue {
    pub(super) value: String,
    pub(super) written_to: Option<String>,
}
