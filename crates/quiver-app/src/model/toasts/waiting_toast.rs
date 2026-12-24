use gpui::SharedString;
use quiver_ui::ToastKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::model) struct WaitingToast {
    pub kind: ToastKind,
    pub message: SharedString,
    pub is_of_an_unsaved_file: bool,
}
