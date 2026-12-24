use gpui::{SharedString, Task};
use quiver_ui::ToastKind;

pub(in crate::model) struct PassingToast {
    pub kind: ToastKind,
    pub message: SharedString,
    pub _end: Task<()>,
}
