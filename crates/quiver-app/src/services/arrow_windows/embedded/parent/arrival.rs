use gpui::Window;
#[cfg(target_os = "linux")]
use quiver_platform::linux::ProcessWindows;

#[cfg(target_os = "linux")]
use super::source::{xlib, Source};
use super::ParentHandle;

pub(crate) struct Arrival {
    #[cfg(target_os = "linux")]
    before: Vec<u32>,
}

#[cfg(target_os = "linux")]
impl Arrival {
    pub fn expected() -> Self {
        let before = ProcessWindows::on_the_screen().and_then(|screen| screen.own());
        Self {
            before: before.unwrap_or_else(|error| {
                log::warn!("could not tell which windows were open: {error}");
                Vec::new()
            }),
        }
    }

    pub fn of(
        self,
        window: &Window,
    ) -> Option<ParentHandle> {
        let id = self.id()?;
        Some(ParentHandle::new(Source::Known(xlib(id.into())), window))
    }

    pub fn id(self) -> Option<u32> {
        let new =
            ProcessWindows::on_the_screen().and_then(|screen| screen.biggest_except(&self.before));
        new.unwrap_or_else(|error| {
            log::warn!("could not find a new window: {error}");
            None
        })
    }
}

#[cfg(not(target_os = "linux"))]
impl Arrival {
    pub fn expected() -> Self {
        Self {}
    }

    pub fn of(
        self,
        window: &Window,
    ) -> Option<ParentHandle> {
        ParentHandle::of(window)
    }
}
