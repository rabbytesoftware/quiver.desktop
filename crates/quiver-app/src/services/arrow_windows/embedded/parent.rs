use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use gpui::{AnyWindowHandle, Window};
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, WindowHandle};

#[cfg(target_os = "linux")]
use super::x11_lookup;

#[derive(Clone)]
pub struct ParentHandle(Arc<Shared>);

struct Shared {
    source: Source,
    window: AnyWindowHandle,
    scale: AtomicU32,
}

enum Source {
    Known(RawWindowHandle),
    #[cfg(target_os = "linux")]
    BiggestOfThisProcess(std::sync::OnceLock<Option<RawWindowHandle>>),
}

unsafe impl Send for Source {}
unsafe impl Sync for Source {}

impl std::fmt::Debug for ParentHandle {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let window = self.window().window_id().as_u64();
        f.debug_tuple("ParentHandle").field(&window).finish()
    }
}

impl PartialEq for ParentHandle {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for ParentHandle {}

impl ParentHandle {
    #[cfg(target_os = "linux")]
    pub(crate) fn of(window: &Window) -> Option<Self> {
        let source = Source::BiggestOfThisProcess(std::sync::OnceLock::new());
        Some(Self::new(source, window))
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn of(window: &Window) -> Option<Self> {
        let raw = HasWindowHandle::window_handle(window).ok()?.as_raw();
        Some(Self::new(Source::Known(raw), window))
    }

    #[cfg(test)]
    pub fn nowhere(window: &Window) -> Self {
        let raw = RawWindowHandle::Web(raw_window_handle::WebWindowHandle::new(0));
        Self::new(Source::Known(raw), window)
    }

    fn new(
        source: Source,
        window: &Window,
    ) -> Self {
        Self(Arc::new(Shared {
            source,
            window: window.window_handle(),
            scale: AtomicU32::new(window.scale_factor().to_bits()),
        }))
    }

    pub(super) fn window(&self) -> AnyWindowHandle {
        self.0.window
    }

    pub(super) fn scale(&self) -> f32 {
        f32::from_bits(self.0.scale.load(Ordering::Relaxed))
    }

    pub(super) fn rescale(
        &self,
        scale: f32,
    ) {
        self.0.scale.store(scale.to_bits(), Ordering::Relaxed);
    }

    fn raw(&self) -> Option<RawWindowHandle> {
        match &self.0.source {
            Source::Known(raw) => Some(*raw),
            #[cfg(target_os = "linux")]
            Source::BiggestOfThisProcess(found) => {
                *found.get_or_init(|| x11_lookup::biggest_except(&[]).map(xlib))
            }
        }
    }
}

impl HasWindowHandle for ParentHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = self.raw().ok_or(HandleError::Unavailable)?;
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

#[cfg(target_os = "linux")]
fn xlib(id: std::ffi::c_ulong) -> RawWindowHandle {
    RawWindowHandle::Xlib(raw_window_handle::XlibWindowHandle::new(id))
}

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
