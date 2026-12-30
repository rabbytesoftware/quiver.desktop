use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    div, px, App, CursorStyle, Div, ElementId, KeyDownEvent, MouseButton, MouseDownEvent,
    SharedString, Window,
};

use quiver_theme::gradient::SidebarSide;

use crate::inspect::{probe, Kind};
use crate::sidebar::frame::frame_sides::from_side;
use crate::sidebar::frame::sidebar_drag::SidebarDrag;
use crate::sidebar::frame::sidebar_place::SidebarPlace;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::focus::keyed_focus;

const FOCUS_LINE: f32 = 2.0;
const FOCUS_INSET: f32 = 2.0;
const FOCUS_INSET_AT_THE_EDGE: f32 = 3.0;

type PressFn = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
type KeyFn = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct SidebarGrip {
    id: ElementId,
    label: SharedString,
    on_press: PressFn,
    on_key: KeyFn,
    side: SidebarSide,
    place: SidebarPlace,
    is_still: bool,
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
            side: SidebarSide::Left,
            place: SidebarPlace::default(),
            is_still: false,
        }
    }

    pub fn still(
        mut self,
        is_still: bool,
    ) -> Self {
        self.is_still = is_still;
        self
    }

    pub(crate) fn beside(
        mut self,
        side: SidebarSide,
        place: SidebarPlace,
    ) -> Self {
        (self.side, self.place) = (side, place);
        self
    }

    fn focus_line(&self) -> Div {
        let inset = match self.place {
            SidebarPlace::Hidden => FOCUS_INSET_AT_THE_EDGE,
            SidebarPlace::Docked | SidebarPlace::Peeking => FOCUS_INSET,
        };
        let line = div()
            .debug_selector(|| "grip-focus".into())
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(FOCUS_LINE));
        from_side(line, self.side, inset)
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
            .then(|| self.focus_line().bg(cx.quiver().palette.tint));
        let selector = self.id.to_string();
        let reported = probe(
            selector.clone(),
            Kind::Other,
            self.label,
            !self.is_still,
            "",
        );
        let (press, key) = (self.on_press, self.on_key);
        let grip = div()
            .id(self.id)
            .debug_selector(move || selector)
            .relative()
            .size_full()
            .child(reported);
        if self.is_still {
            return grip;
        }
        grip.cursor(CursorStyle::ResizeLeftRight)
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
    }
}
