use gpui::Window;
#[cfg(target_os = "linux")]
use quiver_platform::linux::{biggest_window_except, windows_of_this_process};

#[cfg(target_os = "linux")]
use super::source::{xlib, Source};
use super::ParentHandle;

pub(crate) struct Arrival {
    #[cfg(target_os = "linux")]
    before: Option<Vec<u32>>,
}

impl Arrival {
    #[cfg(target_os = "linux")]
    pub fn expected() -> Self {
        Self {
            before: windows_of_this_process(),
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
        let id = biggest_window_except(&self.before?)?;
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
