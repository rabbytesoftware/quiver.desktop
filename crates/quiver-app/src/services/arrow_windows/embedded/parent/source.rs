#[cfg(target_os = "linux")]
use std::sync::OnceLock;

use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, WindowHandle};

#[cfg(target_os = "linux")]
use super::x11_lookup;

pub(super) enum Source {
    Known(RawWindowHandle),
    #[cfg(target_os = "linux")]
    BiggestOfThisProcess(OnceLock<Option<RawWindowHandle>>),
}

unsafe impl Send for Source {}
unsafe impl Sync for Source {}

impl HasWindowHandle for Source {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        match self {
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
