use gpui::{Window, WindowId};

#[inline(always)]
pub fn signal(_name: &str) {}

#[inline(always)]
pub fn state_changed() {}

#[inline(always)]
pub fn frame_painted(
    _window: &Window,
    _title: &str,
) {
}

#[inline(always)]
pub fn window_closed(_window: WindowId) {}

#[inline(always)]
pub fn logged(_line: &str) {}
