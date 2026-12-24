use std::rc::Rc;

use gpui::prelude::*;
use gpui::{div, App, ClickEvent, Div, ElementId, FocusHandle, Stateful, Window};

use crate::style::focus::{keyed_focus, FocusableExt};
use crate::style::focus_ring::FocusRing;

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
        let focus = keyed_focus(&self.id, window, cx);
        let selector = self.id.to_string();
        let element = div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .flex_none();
        if !self.enabled {
            return element;
        }
        let is_focused = focus.is_focused(window);
        reachable(element, &focus)
            .when(is_focused, |element| element.child(self.ring.element()))
            .when_some(self.on_click, |element, act| {
                element.on_click(move |event, window, cx| act(event, window, cx))
            })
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
