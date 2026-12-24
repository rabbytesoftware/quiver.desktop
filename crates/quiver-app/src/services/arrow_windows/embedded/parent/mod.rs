mod arrival;
mod source;
#[cfg(target_os = "linux")]
mod x11_lookup;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use gpui::{AnyWindowHandle, Window};
use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

pub(crate) use arrival::Arrival;
use source::Source;

#[derive(Clone)]
pub struct ParentHandle {
    source: Arc<Source>,
    window: AnyWindowHandle,
    scale: Arc<AtomicU32>,
}

impl std::fmt::Debug for ParentHandle {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        let window = self.window.window_id().as_u64();
        f.debug_tuple("ParentHandle").field(&window).finish()
    }
}

impl PartialEq for ParentHandle {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        Arc::ptr_eq(&self.source, &other.source)
    }
}

impl Eq for ParentHandle {}

impl ParentHandle {
    #[cfg(target_os = "macos")]
    pub(crate) fn of(window: &Window) -> Option<Self> {
        let view = quiver_platform::macos::KeptView::of(window)?;
        Some(Self::new(Source::View(view), window))
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn of(window: &Window) -> Option<Self> {
        let source = Source::BiggestOfThisProcess(std::sync::OnceLock::new());
        Some(Self::new(source, window))
    }

    #[cfg(windows)]
    pub(crate) fn of(window: &Window) -> Option<Self> {
        let raw = HasWindowHandle::window_handle(window).ok()?.as_raw();
        Some(Self::new(Source::Known(raw), window))
    }

    #[cfg(test)]
    pub fn nowhere(window: &Window) -> Self {
        let raw =
            raw_window_handle::RawWindowHandle::Web(raw_window_handle::WebWindowHandle::new(0));
        Self::new(Source::Known(raw), window)
    }

    fn new(
        source: Source,
        window: &Window,
    ) -> Self {
        Self {
            source: Arc::new(source),
            window: window.window_handle(),
            scale: Arc::new(AtomicU32::new(window.scale_factor().to_bits())),
        }
    }

    pub(super) fn window(&self) -> AnyWindowHandle {
        self.window
    }

    pub(super) fn scale(&self) -> f32 {
        f32::from_bits(self.scale.load(Ordering::Relaxed))
    }

    pub(super) fn rescale(
        &self,
        scale: f32,
    ) {
        self.scale.store(scale.to_bits(), Ordering::Relaxed);
    }
}

impl HasWindowHandle for ParentHandle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.source.window_handle()
    }
}
