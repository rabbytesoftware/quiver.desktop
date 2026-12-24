use gpui::{App, MouseDownEvent, Window};

const ZOOMS: usize = 2;

pub fn press_header(
    event: &MouseDownEvent,
    window: &mut Window,
    _: &mut App,
) {
    if window.default_prevented() {
        return;
    }
    if event.click_count == ZOOMS {
        return window.titlebar_double_click();
    }
    move_window(window);
}

#[cfg(target_os = "macos")]
fn move_window(window: &Window) {
    if let Some(view) = quiver_platform::macos::HostView::of(window) {
        quiver_platform::macos::move_window(&view);
    }
}

#[cfg(not(target_os = "macos"))]
fn move_window(window: &Window) {
    window.start_window_move();
}
