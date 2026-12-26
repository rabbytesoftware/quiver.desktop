#[cfg(windows)]
mod win32_windows;

use gpui::{App, Keystroke, Modifiers, Window};

#[cfg(windows)]
pub use self::win32_windows::Win32Windows;

const OPENS_IT: &str = "space";

pub fn open_the_window_menu_by_key(cx: &mut App) {
    cx.observe_keystrokes(|event, window, cx| {
        if asks_for_the_window_menu(&event.keystroke) {
            open_window_menu(window, cx);
        }
    })
    .detach();
}

fn asks_for_the_window_menu(keystroke: &Keystroke) -> bool {
    keystroke.key == OPENS_IT && keystroke.modifiers == Modifiers::alt()
}

#[cfg(windows)]
fn open_window_menu(
    window: &Window,
    cx: &App,
) {
    let Some(handle) = Win32Windows::of(window, cx) else {
        return;
    };
    if let Err(error) = quiver_platform::windows::open_window_menu(handle) {
        log::warn!("{error}");
    }
}

#[cfg(not(windows))]
fn open_window_menu(
    _: &Window,
    _: &App,
) {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alt_and_space_alone_ask_for_the_menu_of_the_window() {
        let asking = [
            "alt-space",
            "space",
            "alt-shift-space",
            "ctrl-alt-space",
            "alt-f4",
        ]
        .map(|keys| asks_for_the_window_menu(&Keystroke::parse(keys).unwrap()));
        assert_eq!(asking, [true, false, false, false, false]);
    }
}
