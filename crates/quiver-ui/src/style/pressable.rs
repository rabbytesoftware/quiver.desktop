use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, App, ClickEvent, Div, ElementId, FocusHandle, Stateful, Window};

use crate::keyboard::drawn_controls::control_drawn;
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
        if !self.enabled {
            return (element, None);
        }
        control_drawn(focus, window, cx);
        let ring = focus.is_focused(window).then(|| {
            let revealed = revealed(&key, window, cx);
            self.ring.element().child(revealed)
        });
        let element = reachable(element, focus).when_some(self.on_click, |element, act| {
            element.on_click(move |event, window, cx| act(event, window, cx))
        });
        (element, ring)
    }
}

fn reachable(
    element: Stateful<Div>,
    focus: &FocusHandle,
) -> Stateful<Div> {
    element
        .cursor_pointer()
        .track_focus(focus)
        .tab_stop(true)
        .no_pointer_focus()
}
