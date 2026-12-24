#[cfg(target_os = "macos")]
use quiver_platform::macos::KeptView;
#[cfg(any(test, not(target_os = "macos")))]
use raw_window_handle::RawWindowHandle;
use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

pub(super) enum Source {
    #[cfg(target_os = "macos")]
    View(KeptView),
    #[cfg(any(test, not(target_os = "macos")))]
    Known(RawWindowHandle),
}

unsafe impl Send for Source {}
unsafe impl Sync for Source {}

impl HasWindowHandle for Source {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        match self {
            #[cfg(target_os = "macos")]
            Self::View(view) => view.window_handle(),
            #[cfg(any(test, not(target_os = "macos")))]
            Self::Known(raw) => Ok(unsafe { WindowHandle::borrow_raw(*raw) }),
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) fn xlib(id: std::ffi::c_ulong) -> RawWindowHandle {
    RawWindowHandle::Xlib(raw_window_handle::XlibWindowHandle::new(id))
}
