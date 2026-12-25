use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    div, point, px, size, Bounds, Context, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, WeakEntity, Window,
};
use quiver_ui::{tooltip, IconButton, IconName, TipExt, TooltipPopup};

use crate::{centre, open};

const APPEARS_AFTER: Duration = Duration::from_millis(500);
const FRAMES_KEPT: usize = 2;
const HEIGHT: f32 = 400.0;
const OVER_THE_WORDS: Point<Pixels> = point(px(10.0), px(10.0));
const BESIDE_THEM: Point<Pixels> = point(px(100.0), px(100.0));

struct Host;

impl Render for Host {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let button =
            |id: &'static str| IconButton::new(id, IconName::Gear).tooltip(tooltip("Hide sidebar"));
        div()
            .size_full()
            .flex()
            .flex_col()
            .justify_between()
            .child(button("top"))
            .child(button("bottom"))
    }
}

fn tooltip_of(
    button: &'static str,
    cx: &mut TestAppContext,
) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let (_, cx) = open(cx, |_, _| Host);
    cx.simulate_resize(size(px(HEIGHT), px(HEIGHT)));
    let at = centre(cx, button);
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.executor().advance_clock(APPEARS_AFTER);
    cx.run_until_parked();
    let bounds = [button, "tooltip"].map(|name| cx.debug_bounds(name).expect(name));
    (bounds[0], bounds[1])
}

#[gpui::test]
fn a_tooltip_opens_below_a_button_at_the_top_of_the_window(cx: &mut TestAppContext) {
    let (button, tip) = tooltip_of("top", cx);
    assert_eq!(tip.top(), button.bottom() + px(6.0));
}

#[gpui::test]
fn a_tooltip_opens_above_a_button_with_room_over_it(cx: &mut TestAppContext) {
    let (button, tip) = tooltip_of("bottom", cx);
    assert_eq!(tip.bottom(), button.top() - px(6.0));
}

#[derive(Default)]
struct Moving {
    is_away: bool,
    is_covered: bool,
    is_gone: bool,
    frames: usize,
}

impl Render for Moving {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        self.frames += 1;
        let words = div()
            .id("words")
            .size(px(30.0))
            .child("7")
            .tip(tooltip("Seven"));
        let placed = div().absolute().top_0().left(px(match self.is_away {
            true => 200.0,
            false => 0.0,
        }));
        div()
            .size_full()
            .relative()
            .when(!self.is_gone, |page| page.child(placed.child(words)))
            .when(self.is_covered, |page| {
                page.child(div().absolute().size_full().occlude())
            })
    }
}

fn shown_after(
    change: fn(&mut Moving),
    cx: &mut TestAppContext,
) -> Option<Bounds<Pixels>> {
    let (view, cx) = open(cx, |_, _| Moving::default());
    cx.simulate_mouse_move(OVER_THE_WORDS, None, Modifiers::none());
    view.update(cx, |view, cx| {
        change(view);
        cx.notify();
    });
    cx.executor().advance_clock(APPEARS_AFTER);
    cx.run_until_parked();
    cx.debug_bounds("tooltip")
}

#[gpui::test]
fn no_tooltip_opens_for_an_element_that_went_from_under_the_pointer(cx: &mut TestAppContext) {
    assert!(shown_after(|_| {}, cx).is_some());
    assert_eq!(shown_after(|view| view.is_away = true, cx), None);
    assert_eq!(shown_after(|view| view.is_covered = true, cx), None);
    assert_eq!(shown_after(|view| view.is_gone = true, cx), None);
}

#[gpui::test]
fn a_tooltip_ends_when_the_pointer_leaves_an_element_without_a_look_of_its_own(
    cx: &mut TestAppContext
) {
    let popups: Rc<RefCell<Vec<WeakEntity<TooltipPopup>>>> = Rc::default();
    let seen = popups.clone();
    cx.update(|cx| {
        cx.observe_new::<TooltipPopup>(move |_, _, cx| seen.borrow_mut().push(cx.weak_entity()))
            .detach();
    });
    let (view, cx) = open(cx, |_, _| Moving::default());
    cx.simulate_mouse_move(OVER_THE_WORDS, None, Modifiers::none());
    cx.executor().advance_clock(APPEARS_AFTER);
    cx.run_until_parked();
    let is_open = || {
        popups
            .borrow()
            .iter()
            .any(|popup| popup.upgrade().is_some())
    };
    let frames = view.read_with(cx, |view, _| view.frames);
    assert!(is_open());

    cx.simulate_mouse_move(BESIDE_THEM, None, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |view, _| view.frames), frames + 1);
    for _ in 0..FRAMES_KEPT {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    assert!(!is_open());
}

#[derive(Default)]
struct Opener {
    has_opened: bool,
}

impl Render for Opener {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        let tip = tooltip("More").not_while_open(self.has_opened);
        let button = IconButton::new("more", IconName::Gear).tooltip(tip);
        div().size_full().child(button)
    }
}

fn hover(
    at: Point<Pixels>,
    cx: &mut VisualTestContext,
) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.executor().advance_clock(APPEARS_AFTER);
    cx.run_until_parked();
}

type Press = fn(Point<Pixels>, &mut VisualTestContext);

#[gpui::test]
fn a_press_ends_the_tooltip_until_the_pointer_was_elsewhere(cx: &mut TestAppContext) {
    let by_pointer = |at, cx: &mut VisualTestContext| cx.simulate_click(at, Modifiers::none());
    let by_menu = |at, cx: &mut VisualTestContext| {
        cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    };
    let by_key = |_, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.focus_next());
        cx.simulate_keystrokes("enter");
    };
    let presses: [Press; 3] = [by_pointer, by_menu, by_key];
    for press in presses {
        let (_, cx) = open(cx, |_, _| Opener::default());
        let at = centre(cx, "more");
        cx.simulate_mouse_move(at, None, Modifiers::none());
        press(at, cx);
        hover(at + point(px(1.0), px(0.0)), cx);
        assert_eq!(cx.debug_bounds("tooltip"), None);

        hover(BESIDE_THEM, cx);
        hover(at, cx);
        assert!(cx.debug_bounds("tooltip").is_some());
    }
}

#[gpui::test]
fn no_tooltip_begins_while_what_the_button_opened_is_open(cx: &mut TestAppContext) {
    let (opener, cx) = open(cx, |_, _| Opener { has_opened: true });
    let at = centre(cx, "more");
    hover(at, cx);
    hover(BESIDE_THEM, cx);
    hover(at, cx);
    assert_eq!(cx.debug_bounds("tooltip"), None);

    opener.update(cx, |opener, cx| {
        opener.has_opened = false;
        cx.notify();
    });
    hover(at + point(px(1.0), px(0.0)), cx);
    assert_eq!(cx.debug_bounds("tooltip"), None);
    hover(BESIDE_THEM, cx);
    hover(at, cx);
    assert!(cx.debug_bounds("tooltip").is_some());
}
