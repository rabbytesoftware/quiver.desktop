use gpui::{AnyWindowHandle, App, Keystroke};

pub(super) fn press(
    window: AnyWindowHandle,
    chord: &str,
    cx: &mut App,
) {
    let Ok(keystroke) = Keystroke::parse(chord) else {
        return;
    };
    window
        .update(cx, |_, window, cx| {
            window.dispatch_keystroke(keystroke, cx);
        })
        .ok();
}
