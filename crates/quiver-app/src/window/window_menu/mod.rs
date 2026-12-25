#[cfg(windows)]
mod win32_window;

use gpui::{App, Keystroke, Modifiers, Window};

#[cfg(windows)]
pub use self::win32_window::win32_window;

const OPENS_IT: &str = "space";

pub fn open_the_window_menu_by_key(cx: &mut App) {
    cx.observe_keystrokes(|event, window, _| {
        if asks_for_the_window_menu(&event.keystroke) {
            open_window_menu(window);
        }
    })
    .detach();
}

fn asks_for_the_window_menu(keystroke: &Keystroke) -> bool {
    keystroke.key == OPENS_IT && keystroke.modifiers == Modifiers::alt()
}

#[cfg(windows)]
fn open_window_menu(window: &Window) {
    let Some(handle) = win32_window(window) else {
        return;
    };
    if let Err(error) = quiver_platform::windows::open_window_menu(handle) {
        log::warn!("{error}");
    }
}

#[cfg(not(windows))]
fn open_window_menu(_: &Window) {}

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
