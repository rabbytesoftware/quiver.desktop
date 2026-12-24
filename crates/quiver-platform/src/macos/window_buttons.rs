use objc2_app_kit::{NSButton, NSWindow, NSWindowButton, NSWindowStyleMask};
use objc2_foundation::NSPoint;
use raw_window_handle::HasWindowHandle;

use super::host_view::HostView;

const BUTTONS: [NSWindowButton; 3] = [
    NSWindowButton::CloseButton,
    NSWindowButton::MiniaturizeButton,
    NSWindowButton::ZoomButton,
];

pub fn place_window_buttons(
    window: &impl HasWindowHandle,
    (left, top): (f64, f64),
) {
    let Some(window) = HostView::of(window).and_then(|view| view.window()) else {
        return;
    };
    if window.styleMask().contains(NSWindowStyleMask::FullScreen) {
        return;
    }
    let bar = title_bar_height(&window);
    let buttons = BUTTONS.map(|button| window.standardWindowButton(button));
    let first = buttons[0]
        .as_ref()
        .map_or(0.0, |button| button.frame().origin.x);
    for button in buttons.iter().flatten() {
        let frame = button.frame();
        let x = left + frame.origin.x - first;
        let y = bar - top - frame.size.height;
        move_button(button, NSPoint::new(x, y));
    }
}

fn move_button(
    button: &NSButton,
    origin: NSPoint,
) {
    if button.frame().origin != origin {
        button.setFrameOrigin(origin);
    }
}

fn title_bar_height(window: &NSWindow) -> f64 {
    let frame = window.frame();
    frame.size.height - window.contentLayoutRect().size.height
}
