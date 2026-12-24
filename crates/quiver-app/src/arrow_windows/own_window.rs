use gpui::{AnyWindowHandle, App};

pub(super) struct OwnWindow {
    pub window: AnyWindowHandle,
    pub on_failure: Box<dyn FnOnce(&mut App)>,
}
