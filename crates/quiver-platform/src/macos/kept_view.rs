use std::mem::ManuallyDrop;

use objc2::MainThreadMarker;
use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

use super::host_view::HostView;

pub struct KeptView(ManuallyDrop<HostView>);

unsafe impl Send for KeptView {}
unsafe impl Sync for KeptView {}

impl KeptView {
    pub fn of(window: &impl HasWindowHandle) -> Option<Self> {
        MainThreadMarker::new()?;
        HostView::of(window).map(ManuallyDrop::new).map(Self)
    }
}

impl HasWindowHandle for KeptView {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.0.window_handle()
    }
}

impl Drop for KeptView {
    fn drop(&mut self) {
        if MainThreadMarker::new().is_none() {
            return;
        }
        unsafe { ManuallyDrop::drop(&mut self.0) };
    }
}
