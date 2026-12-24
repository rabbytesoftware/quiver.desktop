use gpui::{AnyWindowHandle, App};

use super::unsaved_files::UnsavedFiles;

pub(super) struct OwnWindow {
    pub window: AnyWindowHandle,
    pub unsaved: UnsavedFiles,
    pub on_failure: Box<dyn FnOnce(&mut App)>,
}
