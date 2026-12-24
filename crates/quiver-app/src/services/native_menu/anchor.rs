#[cfg(not(target_os = "linux"))]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[derive(Clone, Copy)]
pub struct MenuAnchor {
    #[cfg(not(target_os = "linux"))]
    raw: Option<RawWindowHandle>,
}

unsafe impl Send for MenuAnchor {}

impl MenuAnchor {
    #[cfg(not(target_os = "linux"))]
    pub fn of(window: &gpui::Window) -> Self {
        Self {
            raw: HasWindowHandle::window_handle(window)
                .ok()
                .map(|handle| handle.as_raw()),
        }
    }

    #[cfg(target_os = "linux")]
    pub fn of(_: &gpui::Window) -> Self {
        Self {}
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn raw(self) -> Option<RawWindowHandle> {
        self.raw
    }
}
