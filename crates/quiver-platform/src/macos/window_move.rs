use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;

use super::HostView;

pub fn move_window(view: &HostView) {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let pressed = NSApplication::sharedApplication(main_thread).currentEvent();
    if let Some((window, press)) = view.window().zip(pressed) {
        window.performWindowDragWithEvent(&press);
    }
}
