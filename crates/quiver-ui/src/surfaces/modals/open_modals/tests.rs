use std::cell::RefCell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, Context, Entity, Focusable, KeyDownEvent, TestAppContext, VisualTestContext, WindowOptions,
};
use quiver_theme::gradient::Backing;
use quiver_theme::{Mode, Tokens};

use super::*;
use crate::surfaces::alerts::open_alert::OpenAlert;
use crate::surfaces::alerts::open_alerts::{end_alert, keep_alert};
use crate::{Dialog, Input, InputState};

const LOWER: [usize; 2] = [0, 1];
const UPPER: usize = 2;

struct Asking {
    fields: [Entity<InputState>; 3],
    first: usize,
    is_upper_open: bool,
    heard: Vec<&'static str>,
}

impl Asking {
    fn field(
        &self,
        index: usize,
    ) -> Input {
        Input::new(("field", index), &self.fields[index])
    }

    fn dialog(
        &self,
        id: &'static str,
        first: usize,
        cx: &Context<Self>,
    ) -> Dialog {
        let asking = cx.weak_entity();
        Dialog::new(id)
            .show_close(false)
            .first_focus(&self.fields[first].focus_handle(cx))
            .on_dismiss(move |_, cx| {
                asking
                    .update(cx, |asking, _| asking.heard.push(id))
                    .unwrap();
            })
    }
}

impl Render for Asking {
    fn render(
        &mut self,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let upper = self
            .dialog("upper", UPPER, cx)
            .open(self.is_upper_open)
            .child(self.field(UPPER));
        let shown = LOWER.into_iter().filter(|index| *index >= self.first);
        let lower = self
            .dialog("lower", self.first, cx)
            .open(true)
            .children(shown.map(|index| self.field(index)));
        let page = div().id("page").size_full();
        page.on_key_down(cx.listener(|asking, event: &KeyDownEvent, _, _| {
            if event.keystroke.key == "escape" {
                asking.heard.push("page");
            }
        }))
        .child(lower)
        .child(upper)
    }
}

fn asking(cx: &mut TestAppContext) -> (Entity<Asking>, &mut VisualTestContext) {
    cx.update(|cx| {
        let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
        crate::install(cx, Mode::Light, Backing::Opaque, &tokens);
    });
    let slot = Rc::new(RefCell::new(None));
    let built = slot.clone();
    let window = cx.update(|cx| {
        let root = move |window: &mut Window, cx: &mut App| {
            let fields = [(); 3].map(|()| cx.new(|cx| InputState::new(window, cx)));
            let asking = cx.new(|_| Asking {
                fields,
                first: 0,
                is_upper_open: false,
                heard: Vec::new(),
            });
            built.replace(Some(asking.clone()));
            crate::window_root(asking, window, cx)
        };
        cx.open_window(WindowOptions::default(), root).unwrap()
    });
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    let asking = slot.take().unwrap();
    cx.run_until_parked();
    (asking, cx)
}

fn change(
    asking: &Entity<Asking>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut Asking),
) {
    asking.update(cx, |asking, cx| {
        change(asking);
        cx.notify();
    });
    cx.run_until_parked();
}

fn typed(
    asking: &Entity<Asking>,
    cx: &VisualTestContext,
) -> [String; 3] {
    asking.read_with(cx, |asking, cx| {
        let fields = asking.fields.each_ref();
        fields.map(|field| field.read(cx).value().to_string())
    })
}

#[gpui::test]
fn only_the_top_one_has_the_keyboard_and_the_one_below_gets_it_back_where_it_was(
    cx: &mut TestAppContext
) {
    let (asking, cx) = asking(cx);
    cx.simulate_keystrokes("tab");
    cx.simulate_input("ab");
    change(&asking, cx, |asking| asking.is_upper_open = true);
    cx.simulate_input("cd");
    cx.simulate_keystrokes("tab");
    cx.simulate_input("ef");
    assert_eq!(typed(&asking, cx), ["", "ab", "cdef"]);

    change(&asking, cx, |asking| asking.is_upper_open = false);
    cx.simulate_input("gh");
    assert_eq!(typed(&asking, cx), ["", "abgh", "cdef"]);
}

#[gpui::test]
fn only_the_top_one_hears_escape_and_not_the_page_behind(cx: &mut TestAppContext) {
    let (asking, cx) = asking(cx);
    change(&asking, cx, |asking| asking.is_upper_open = true);
    cx.simulate_keystrokes("escape");
    change(&asking, cx, |asking| asking.is_upper_open = false);
    cx.simulate_keystrokes("escape");
    asking.read_with(cx, |asking, _| assert_eq!(asking.heard, ["upper", "lower"]));
}

#[gpui::test]
fn the_first_field_of_each_step_has_the_keyboard(cx: &mut TestAppContext) {
    let (asking, cx) = asking(cx);
    cx.simulate_input("ab");
    change(&asking, cx, |asking| asking.first = 1);
    cx.simulate_input("cd");
    assert_eq!(typed(&asking, cx), ["ab", "cd", ""]);
}

#[gpui::test]
fn no_field_has_the_keyboard_behind_an_alert_and_the_top_one_has_it_afterwards(
    cx: &mut TestAppContext
) {
    let (asking, cx) = asking(cx);
    cx.simulate_keystrokes("tab");
    let focused = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        cx.update(|window, cx| window.focused(cx))
    };
    let field = |index: usize, cx: &mut VisualTestContext| {
        asking.read_with(cx, |asking, cx| asking.fields[index].focus_handle(cx))
    };
    let window = cx.update(|window, _| window.window_handle().window_id());
    for (is_upper_open, expected) in [(false, LOWER[1]), (true, UPPER)] {
        cx.update(|_, cx| keep_alert(window, OpenAlert::default(), cx));
        change(&asking, cx, |asking| asking.is_upper_open = is_upper_open);
        assert_eq!(focused(cx), None);

        cx.update(|_, cx| end_alert(window, cx));
        let expected = field(expected, cx);
        assert_eq!(focused(cx), Some(expected));
    }
}
