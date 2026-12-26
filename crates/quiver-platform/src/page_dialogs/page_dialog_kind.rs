#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageDialogKind {
    Tell,
    Confirm,
    Ask { proposed: String },
}
