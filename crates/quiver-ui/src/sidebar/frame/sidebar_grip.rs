use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, App, CursorStyle, Div, ElementId, KeyDownEvent, MouseButton, MouseDownEvent,
    SharedString, Window,
};

use crate::inspect::{probe, Kind};
use crate::sidebar::frame::sidebar_drag::SidebarDrag;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::keyed_focus;

const FOCUS_LINE: f32 = 2.0;
const FOCUS_INSET: f32 = 2.0;

type PressFn = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
type KeyFn = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SidebarGrip {
    id: ElementId,
    label: SharedString,
    on_press: PressFn,
    on_key: KeyFn,
}

impl SidebarGrip {
    pub(crate) const WIDTH: f32 = 7.0;
    pub(crate) const OVERLAP: f32 = 3.0;

    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        on_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
        on_key: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on_press: Rc::new(on_press),
            on_key: Rc::new(on_key),
        }
    }
}

impl RenderOnce for SidebarGrip {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let focus = keyed_focus(&self.id, window, cx);
        let line = focus
            .is_focused(window)
            .then(|| focus_line().bg(cx.quiver().palette.tint));
        let selector = self.id.to_string();
        let reported = probe(selector.clone(), Kind::Other, self.label, true, "");
        let (press, key) = (self.on_press, self.on_key);
        div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .size_full()
            .cursor(CursorStyle::ResizeLeftRight)
            .track_focus(&focus)
            .tab_stop(true)
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                window.prevent_default();
                press(event, window, cx);
            })
            .on_key_down(move |event, window, cx| key(event, window, cx))
            .on_drag(SidebarDrag, |drag, _, _, cx| {
                let drag = *drag;
                cx.new(|_| drag)
            })
            .children(line)
            .child(reported)
    }
}

fn focus_line() -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .left(px(FOCUS_INSET))
        .w(px(FOCUS_LINE))
}
