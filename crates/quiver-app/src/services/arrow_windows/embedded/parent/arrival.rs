use gpui::Window;

#[cfg(target_os = "linux")]
use super::source::{xlib, Source};
#[cfg(target_os = "linux")]
use super::x11_lookup;
use super::ParentHandle;

pub(crate) struct Arrival {
    #[cfg(target_os = "linux")]
    before: Vec<std::ffi::c_ulong>,
}

impl Arrival {
    #[cfg(target_os = "linux")]
    pub fn expected() -> Self {
        Self {
            before: x11_lookup::of_this_process(),
        }
    }

    #[cfg(not(target_os = "linux"))]
    pub fn expected() -> Self {
        Self {}
    }

    #[cfg(target_os = "linux")]
    pub fn of(
        self,
        window: &Window,
    ) -> Option<ParentHandle> {
        let id = x11_lookup::biggest_except(&self.before)?;
        Some(ParentHandle::new(Source::Known(xlib(id)), window))
    }

    #[cfg(not(target_os = "linux"))]
    pub fn of(
        self,
        window: &Window,
    ) -> Option<ParentHandle> {
        ParentHandle::of(window)
    }
}
