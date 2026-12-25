use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn win32_window(window: &Window) -> Option<isize> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}
