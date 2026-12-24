use super::arrow_dialog::ArrowDialog;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct AskedDialog {
    pub(super) host: String,
    pub(super) identity: String,
    pub(super) dialog: ArrowDialog,
}
