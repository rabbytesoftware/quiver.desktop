mod host;
mod moving;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{point, px, size, Bounds, Modifiers, Pixels, Point, TestAppContext, WeakEntity};
use quiver_ui::TooltipPopup;

use crate::{centre, open};
use host::Host;
use moving::Moving;

const APPEARS_AFTER: Duration = Duration::from_millis(500);
const FRAMES_KEPT: usize = 2;
const HEIGHT: f32 = 400.0;
const OVER_THE_WORDS: Point<Pixels> = point(px(10.0), px(10.0));
const BESIDE_THEM: Point<Pixels> = point(px(100.0), px(100.0));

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
