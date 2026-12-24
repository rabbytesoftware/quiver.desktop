use gpui::prelude::*;
use gpui::{
    div, point, px, Bounds, Context, Entity, EntityInputHandler, Pixels, TestAppContext,
    VisualTestContext, Window,
};
use quiver_ui::{Input, InputLook, InputState};

use crate::open;

const LOOKS: [InputLook; 2] = [InputLook::Setting, InputLook::RowNumber];
const AFTER_THE_TEXT: f32 = 16.0;
const ROUNDING: f32 = 2.0;

struct Host {
    state: Entity<InputState>,
    look: InputLook,
}

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .child(Input::new("number", &self.state).look(self.look))
    }
}

fn field<'a>(
    value: &'static str,
    look: InputLook,
    cx: &'a mut TestAppContext,
) -> (Entity<InputState>, &'a mut VisualTestContext) {
    let (host, cx) = open(cx, move |window, cx| Host {
        state: cx.new(|cx| InputState::new(window, cx).default_value(value)),
        look,
    });
    let state = host.read_with(cx, |host, _| host.state.clone());
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    cx.run_until_parked();
    (state, cx)
}

fn letter_at(
    state: &Entity<InputState>,
    left: Pixels,
    cx: &mut VisualTestContext,
) -> Option<usize> {
    let middle = cx.debug_bounds("number").unwrap().center().y;
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.character_index_for_point(point(left, middle), window, cx)
        })
    })
}

fn assert_whole_at_the_right(
    state: &Entity<InputState>,
    expected: &str,
    cx: &mut VisualTestContext,
) {
    let typed = state.read_with(cx, |state, _| state.value());
    assert_eq!(typed, expected);
    let whole = cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            let nowhere = Bounds::default();
            state.bounds_for_range(0..expected.len(), nowhere, window, cx)
        })
    });
    let field = cx.debug_bounds("number").unwrap();
    let left = field.right() - px(AFTER_THE_TEXT) - whole.unwrap().size.width;
    assert!(left > field.left(), "{expected} has room");
    let around = [left - px(ROUNDING), left + px(ROUNDING)].map(|at| letter_at(state, at, cx));
    assert_eq!(around, [None, Some(0)], "{expected}");
}

#[gpui::test]
fn a_number_stands_whole_at_the_right_wherever_its_caret_is(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (state, cx) = field("20", look, cx);
        assert_whole_at_the_right(&state, "20", cx);
        for key in ["end", "home", "right", "end"] {
            cx.simulate_keystrokes(key);
            cx.run_until_parked();
            assert_whole_at_the_right(&state, "20", cx);
        }
    }
}

#[gpui::test]
fn a_number_stays_whole_while_it_is_typed(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (state, cx) = field("", look, cx);
        for (digit, shown) in [("2", "2"), ("0", "20"), ("4", "204"), ("8", "2048")] {
            cx.simulate_input(digit);
            cx.run_until_parked();
            assert_whole_at_the_right(&state, shown, cx);
        }
        for shown in ["204", "20", "2"] {
            cx.simulate_keystrokes("backspace");
            cx.run_until_parked();
            assert_whole_at_the_right(&state, shown, cx);
        }
    }
}

#[gpui::test]
fn a_number_that_was_too_long_is_whole_again_once_it_fits(cx: &mut TestAppContext) {
    for look in LOOKS {
        let (state, cx) = field("", look, cx);
        cx.simulate_input("12345678901234567890");
        cx.run_until_parked();
        for _ in 0..17 {
            cx.simulate_keystrokes("backspace");
            cx.run_until_parked();
        }
        assert_whole_at_the_right(&state, "123", cx);
    }
}
