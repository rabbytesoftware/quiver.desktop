use std::rc::Rc;

use gpui::{App, InteractiveElement, Keystroke, MouseButton, ParentElement, Window};
use quiver_ui::{MenuPlace, OpenerBounds};

const MENU_KEY: &str = "menu";
const WITH_SHIFT: &str = "f10";

fn asks_for_menu(pressed: &Keystroke) -> bool {
    let held = pressed.modifiers;
    match pressed.key.as_str() {
        MENU_KEY => !held.modified(),
        WITH_SHIFT => held.shift && held.number_of_modifiers() == 1,
        _ => false,
    }
}

pub trait AsksForMenu: InteractiveElement + ParentElement + Sized {
    fn on_menu(
        self,
        open: impl Fn(MenuPlace, &mut Window, &mut App) + 'static,
    ) -> Self {
        let (open, bounds) = (Rc::new(open), OpenerBounds::default());
        let by_key = open.clone();
        self.child(bounds.follow())
            .on_right_click(move |window, cx| open(MenuPlace::AtPointer, window, cx))
            .on_key_down(move |event, window, cx| {
                if asks_for_menu(&event.keystroke) {
                    cx.stop_propagation();
                    by_key(bounds.place(), window, cx);
                }
            })
    }

    #[cfg(target_os = "macos")]
    fn on_right_click(
        self,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_down(MouseButton::Right, move |_, window, cx| {
            cx.stop_propagation();
            open(window, cx);
        })
    }

    #[cfg(not(target_os = "macos"))]
    fn on_right_click(
        self,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mouse_up(MouseButton::Right, move |_, window, cx| {
            cx.stop_propagation();
            open(window, cx);
        })
    }
}

impl<T: InteractiveElement + ParentElement> AsksForMenu for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_f10_and_the_menu_key_ask_for_a_menu() {
        for (keys, expected) in [
            ("menu", true),
            ("shift-f10", true),
            ("f10", false),
            ("ctrl-shift-f10", false),
            ("ctrl-menu", false),
            ("enter", false),
        ] {
            let pressed = Keystroke::parse(keys).unwrap();
            assert_eq!(asks_for_menu(&pressed), expected, "{keys}");
        }
    }
}
