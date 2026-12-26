use gpui::prelude::*;
use gpui::{ClipboardItem, Context, Entity, Modifiers, TestAppContext, Window};
use quiver_ui::{Input, InputState};

use crate::{centre, open};

const COPY: &str = if cfg!(target_os = "macos") {
    "cmd-c"
} else {
    "ctrl-c"
};
const CUT: &str = if cfg!(target_os = "macos") {
    "cmd-x"
} else {
    "ctrl-x"
};
const SELECT_ALL: &str = if cfg!(target_os = "macos") {
    "cmd-a"
} else {
    "ctrl-a"
};

struct Host {
    state: Entity<InputState>,
    is_masked: bool,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        Input::new("secret", &self.state).masked(self.is_masked)
    }
}

#[gpui::test]
fn a_masked_field_is_neither_copied_nor_cut(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        state: cx.new(|cx| InputState::new(window, cx).default_value("hunter2")),
        is_masked: true,
    });
    let field = centre(cx, "secret");
    cx.simulate_click(field, Modifiers::none());
    for (is_masked, keys, copied, left) in [
        (true, COPY, "before", "hunter2"),
        (true, CUT, "before", "hunter2"),
        (false, COPY, "hunter2", "hunter2"),
        (false, CUT, "hunter2", ""),
    ] {
        host.update(cx, |host, cx| {
            host.is_masked = is_masked;
            cx.notify();
        });
        cx.run_until_parked();
        cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
        cx.simulate_keystrokes(SELECT_ALL);
        cx.simulate_keystrokes(keys);
        let held = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(held.as_deref(), Some(copied), "{is_masked} {keys}");
        let value = host.read_with(cx, |host, cx| host.state.read(cx).value());
        assert_eq!(value, left, "{is_masked} {keys}");
    }
}
