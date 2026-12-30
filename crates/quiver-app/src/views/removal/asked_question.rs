use gpui::WeakEntity;
use quiver_ui::OpenQuestion;

use super::RemovalDialog;

#[derive(Default)]
pub(super) enum AskedQuestion {
    #[default]
    Waiting,
    Alert(OpenQuestion),
    Dialog(WeakEntity<RemovalDialog>),
    Over,
}
