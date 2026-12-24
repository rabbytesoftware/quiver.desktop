use gpui::{AnyWindowHandle, App};
use quiver_ui::OpenNotice;

use super::unsaved_files::UnsavedFiles;

pub(super) struct OwnWindow {
    pub window: AnyWindowHandle,
    pub unsaved: UnsavedFiles,
    pub notice: Option<OpenNotice>,
    pub on_failure: Box<dyn FnOnce(&mut App)>,
}
