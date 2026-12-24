use std::ffi::c_void;
use std::ptr::NonNull;

use objc2::rc::Retained;
use objc2_app_kit::{NSView, NSWindow};
use raw_window_handle::{
    AppKitWindowHandle, HandleError, HasWindowHandle, RawWindowHandle, WindowHandle,
};

#[derive(Debug, Clone)]
pub struct HostView(Retained<NSView>);

impl HostView {
    pub fn of(window: &impl HasWindowHandle) -> Option<Self> {
        let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        unsafe { Retained::retain(handle.ns_view.cast::<NSView>().as_ptr()) }.map(Self)
    }

    pub(super) fn wrapping(view: Retained<NSView>) -> Self {
        Self(view)
    }

    pub(super) fn view(&self) -> &NSView {
        &self.0
    }

    pub(super) fn window(&self) -> Option<Retained<NSWindow>> {
        self.0.window()
    }
}

impl HasWindowHandle for HostView {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let view = NonNull::from(&*self.0).cast::<c_void>();
        let handle = RawWindowHandle::AppKit(AppKitWindowHandle::new(view));
        Ok(unsafe { WindowHandle::borrow_raw(handle) })
    }
}
