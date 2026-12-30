mod source;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

use gpui::{AnyWindowHandle, App, Window};
use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

#[cfg(target_os = "linux")]
use source::xlib;
use source::Source;

#[cfg(target_os = "linux")]
use crate::services::X11Windows;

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
    #[cfg(target_os = "linux")]
    pub(crate) fn of(
        window: &Window,
        cx: &App,
    ) -> Option<Self> {
        let id = X11Windows::of(window.window_handle().window_id(), cx)?;
        Some(Self::new(Source::Known(xlib(id)), window))
    }

    #[cfg(target_os = "macos")]
    pub(crate) fn of(
        window: &Window,
        _: &App,
    ) -> Option<Self> {
        let view = quiver_platform::macos::KeptView::of(window)?;
        Some(Self::new(Source::View(view), window))
    }

    #[cfg(windows)]
    pub(crate) fn of(
        window: &Window,
        _: &App,
    ) -> Option<Self> {
        let raw = HasWindowHandle::window_handle(window).ok()?.as_raw();
        Some(Self::new(Source::Known(raw), window))
    }

    #[cfg(test)]
    pub fn nowhere() -> Self {
        use gpui::{Empty, WindowId};
        use raw_window_handle::{RawWindowHandle, WebWindowHandle};

        let raw = RawWindowHandle::Web(WebWindowHandle::new(0));
        Self {
            source: Arc::new(Source::Known(raw)),
            window: gpui::WindowHandle::<Empty>::new(WindowId::from(1)).into(),
            scale: Arc::new(AtomicU32::new(1_f32.to_bits())),
        }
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
