#[cfg(target_os = "linux")]
use std::sync::OnceLock;

#[cfg(target_os = "macos")]
use quiver_platform::macos::KeptView;
#[cfg(any(test, not(target_os = "macos")))]
use raw_window_handle::RawWindowHandle;
use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

#[cfg(target_os = "linux")]
use super::x11_lookup;

pub(super) enum Source {
    #[cfg(target_os = "macos")]
    View(KeptView),
    #[cfg(any(test, not(target_os = "macos")))]
    Known(RawWindowHandle),
    #[cfg(target_os = "linux")]
    BiggestOfThisProcess(OnceLock<Option<RawWindowHandle>>),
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
            #[cfg(target_os = "linux")]
            Self::BiggestOfThisProcess(found) => {
                let raw = *found.get_or_init(|| x11_lookup::biggest_except(&[]).map(xlib));
                let raw = raw.ok_or(HandleError::Unavailable)?;
                Ok(unsafe { WindowHandle::borrow_raw(raw) })
            }
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) fn xlib(id: std::ffi::c_ulong) -> RawWindowHandle {
    RawWindowHandle::Xlib(raw_window_handle::XlibWindowHandle::new(id))
}
