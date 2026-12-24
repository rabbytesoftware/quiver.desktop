use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, App, ClickEvent, Div, ElementId, FocusHandle, Stateful, Window};

use crate::presses::{clicked, forget_a_press_on};
use crate::style::focus::{keyed_focus, FocusableExt};
use crate::style::focus_ring::FocusRing;
use crate::style::reveal::revealed;

pub(crate) const DISABLED_OPACITY: f32 = 0.4;

pub(crate) type ClickFn = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) struct Pressable {
    pub id: ElementId,
    pub enabled: bool,
    pub ring: FocusRing,
    pub on_click: Option<ClickFn>,
}

impl Pressable {
    pub(crate) fn element(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let (element, ring) = self.apart(window, cx);
        element.children(ring)
    }

    pub(crate) fn apart(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> (Stateful<Div>, Option<Div>) {
        let focus = keyed_focus(&self.id, window, cx);
        self.apart_through(&focus, window, cx)
    }

    pub(crate) fn apart_through(
        self,
        focus: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> (Stateful<Div>, Option<Div>) {
        let (key, selector) = (self.id.clone(), self.id.to_string());
        let element = div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .flex_none();
        let element = in_order(element, focus, self.enabled);
        if !self.enabled || !focus.is_focused(window) {
            forget_a_press_on(focus, cx);
        }
        let ring = focus.is_focused(window).then(|| {
            let revealed = revealed(&key, window, cx);
            self.ring.element().child(revealed)
        });
        let act = self.on_click.filter(|_| self.enabled);
        let element = element.when_some(act, |element, act| clicked(element, focus, act));
        (element, ring)
    }
}

fn in_order(
    element: Stateful<Div>,
    focus: &FocusHandle,
    is_stop: bool,
) -> Stateful<Div> {
    element
        .track_focus(&focus.clone().tab_stop(is_stop))
        .no_pointer_focus()
        .when(is_stop, Styled::cursor_pointer)
}
