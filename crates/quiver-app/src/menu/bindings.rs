use gpui::{KeyBinding, NoAction};

use super::actions::{
    CloseWindow, Copy, Cut, FocusNext, FocusPage, FocusPrevious, GoBack, GoForward, OpenSettings,
    Paste, Quit, ReloadPage, SelectAll, ToggleConsole,
};

pub const ARROW_WINDOW: &str = "ArrowWindow";
const TEXT_FIELD: &str = "Input";
const MENU_ONLY: &str = "QuiverPageEdit";
const WALKING_KEYS: [&str; 2] = ["tab", "shift-tab"];
const SHELL_KEYS: [&str; 6] = [
    "secondary-[",
    "secondary-]",
    "secondary-,",
    "secondary-`",
    "alt-left",
    "alt-right",
];

pub(super) fn bindings() -> Vec<KeyBinding> {
    [shell(), arrow_window(), text_field(), edit_menu()].concat()
}

fn shell() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("secondary-q", Quit, None),
        KeyBinding::new("secondary-w", CloseWindow, None),
        KeyBinding::new("secondary-[", GoBack, None),
        KeyBinding::new("secondary-]", GoForward, None),
        KeyBinding::new("alt-left", GoBack, None),
        KeyBinding::new("alt-right", GoForward, None),
        KeyBinding::new("secondary-,", OpenSettings, None),
        KeyBinding::new("secondary-`", ToggleConsole, None),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]
}

fn arrow_window() -> Vec<KeyBinding> {
    let scope = Some(ARROW_WINDOW);
    let silenced = SHELL_KEYS.map(|keys| KeyBinding::new(keys, NoAction, scope));
    let to_the_page = WALKING_KEYS.map(|keys| KeyBinding::new(keys, FocusPage, scope));
    let mut bindings = Vec::from(silenced);
    bindings.extend(to_the_page);
    bindings.push(KeyBinding::new("secondary-r", ReloadPage, scope));
    bindings
}

fn text_field() -> Vec<KeyBinding> {
    if cfg!(target_os = "macos") {
        return Vec::new();
    }
    ["alt-left", "alt-right"]
        .map(|keys| KeyBinding::new(keys, NoAction, Some(TEXT_FIELD)))
        .into()
}

fn edit_menu() -> Vec<KeyBinding> {
    if !cfg!(target_os = "macos") {
        return Vec::new();
    }
    let scope = Some(MENU_ONLY);
    vec![
        KeyBinding::new("cmd-x", Cut, scope),
        KeyBinding::new("cmd-c", Copy, scope),
        KeyBinding::new("cmd-v", Paste, scope),
        KeyBinding::new("cmd-a", SelectAll, scope),
    ]
}

#[cfg(test)]
mod tests {
    use gpui::{Action, KeyContext, Keymap, Keystroke};

    use super::*;

    const ROOT: &str = "Root";

    fn pressed(
        keys: &str,
        contexts: &[&str],
    ) -> Option<Box<dyn Action>> {
        let keymap = Keymap::new(bindings());
        let contexts: Vec<KeyContext> = contexts
            .iter()
            .map(|context| KeyContext::parse(context).unwrap())
            .collect();
        let (found, _) = keymap.bindings_for_input(&[Keystroke::parse(keys).unwrap()], &contexts);
        found.first().map(|binding| binding.action().boxed_clone())
    }

    fn name(action: Option<Box<dyn Action>>) -> Option<&'static str> {
        action.map(|action| action.name())
    }

    #[test]
    fn the_shell_s_keys_work_whatever_has_the_focus_but_a_text_field_keeps_its_own() {
        let back = Some(GoBack.name());
        assert_eq!(name(pressed("alt-left", &[])), back);
        assert_eq!(name(pressed("alt-left", &[ROOT])), back);
        assert_eq!(name(pressed("secondary-[", &[ROOT, TEXT_FIELD])), back);
        if !cfg!(target_os = "macos") {
            assert_eq!(name(pressed("alt-left", &[ROOT, TEXT_FIELD])), None);
            assert_eq!(name(pressed("alt-right", &[ROOT, TEXT_FIELD])), None);
        }
    }

    #[test]
    fn an_arrow_s_window_reloads_closes_and_quits_and_never_moves_the_shell() {
        let contexts = [ROOT, ARROW_WINDOW];
        for (keys, wanted) in [
            ("secondary-r", Some(ReloadPage.name())),
            ("secondary-w", Some(CloseWindow.name())),
            ("secondary-q", Some(Quit.name())),
            ("tab", Some(FocusPage.name())),
            ("shift-tab", Some(FocusPage.name())),
        ] {
            assert_eq!(name(pressed(keys, &contexts)), wanted, "{keys}");
        }
        for keys in SHELL_KEYS {
            assert_eq!(name(pressed(keys, &contexts)), None, "{keys}");
        }
        assert_eq!(name(pressed("secondary-r", &[ROOT])), None);
    }

    #[test]
    fn the_edit_menu_s_keys_belong_to_the_menu_and_never_to_an_element() {
        for keys in ["cmd-x", "cmd-c", "cmd-v", "cmd-a"] {
            assert_eq!(name(pressed(keys, &[ROOT, TEXT_FIELD])), None, "{keys}");
        }
    }
}
