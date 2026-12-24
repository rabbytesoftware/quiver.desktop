use gpui::prelude::*;
use gpui::{Context, Entity, Modifiers, TestAppContext, Window};
use quiver_ui::{InputState, SearchInput};

use crate::{centre, open};

struct Host {
    state: Entity<InputState>,
    escapes: usize,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let host = cx.entity();
        SearchInput::new("search", &self.state)
            .on_escape(move |_, cx| host.update(cx, |host, _| host.escapes += 1))
    }
}

#[gpui::test]
fn clear_empties_the_search(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        state: cx.new(|cx| InputState::new(window, cx).default_value("brave")),
        escapes: 0,
    });
    let clear = centre(cx, "search-clear");
    cx.simulate_click(clear, Modifiers::none());
    let value = host.read_with(cx, |host, cx| host.state.read(cx).value());
    assert_eq!(value, "");
}

#[gpui::test]
fn escape_is_told_only_while_the_field_has_the_focus(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        state: cx.new(|cx| InputState::new(window, cx)),
        escapes: 0,
    });
    let escapes = |cx: &gpui::VisualTestContext| host.read_with(cx, |host, _| host.escapes);
    cx.simulate_keystrokes("escape");
    assert_eq!(escapes(cx), 0);
    let field = centre(cx, "search");
    cx.simulate_click(field, Modifiers::none());
    cx.simulate_keystrokes("escape");
    assert_eq!(escapes(cx), 1);
}
