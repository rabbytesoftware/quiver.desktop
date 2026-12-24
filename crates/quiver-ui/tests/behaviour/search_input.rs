use gpui::prelude::*;
use gpui::{Context, Entity, Modifiers, TestAppContext, Window};
use quiver_ui::{InputState, SearchInput};

use crate::{centre, open};

struct Host {
    state: Entity<InputState>,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        SearchInput::new("search", &self.state)
    }
}

#[gpui::test]
fn clear_empties_the_search(cx: &mut TestAppContext) {
    let (host, cx) = open(cx, |window, cx| Host {
        state: cx.new(|cx| InputState::new(window, cx).default_value("brave")),
    });
    let clear = centre(cx, "search-clear");
    cx.simulate_click(clear, Modifiers::none());
    let value = host.read_with(cx, |host, cx| host.state.read(cx).value());
    assert_eq!(value, "");
}
