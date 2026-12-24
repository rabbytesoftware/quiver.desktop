use gpui::{AnyWindowHandle, App};
use quiver_ui::OpenAlert;

use super::unsaved_files::UnsavedFiles;

pub(super) struct OwnWindow {
    pub window: AnyWindowHandle,
    pub unsaved: UnsavedFiles,
    pub notice: Option<OpenAlert>,
    pub on_failure: Box<dyn FnOnce(&mut App)>,
}
