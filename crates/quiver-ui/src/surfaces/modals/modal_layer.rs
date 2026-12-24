use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    anchored, black, div, point, px, AnyElement, App, ElementId, FocusHandle, MouseButton, Window,
};

use crate::motion::easing::LINEAR;
use crate::motion::glide::entered;
use crate::motion::pace::Pace;
use crate::style::focus::keyed_container_focus;
use crate::style::ids::child_id;
use crate::surfaces::layers::layer::layer;
use crate::surfaces::modals::dismissal::Dismissal;
use crate::surfaces::modals::modal_stay::ModalStay;
use crate::surfaces::modals::open_modals;
use crate::surfaces::modals::placement::Placement;

const FADE: Pace = Pace {
    span: Duration::from_millis(200),
    curve: LINEAR,
};
const BACKDROP_OPACITY: f32 = 0.32;
const PRIORITY: usize = 10;

pub(crate) struct ModalLayer {
    pub id: ElementId,
    pub placement: Placement,
    pub inset: f32,
    pub popup: AnyElement,
    pub first: Option<FocusHandle>,
    pub dismissal: Dismissal,
}

impl ModalLayer {
    pub(crate) fn into_element(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let shown = faded_in(&self.id, window, cx);
        let popup = popup_focus(&self.id, window, cx);
        let stay_id = child_id(&self.id, "stay");
        let stay = popup.clone();
        window.use_keyed_state(stay_id, cx, |window, cx| ModalStay::begin(stay, window, cx));
        open_modals::drawn(popup, self.first, window, cx);
        let screen = div()
            .flex()
            .size_full()
            .p(px(self.inset))
            .bg(black().opacity(BACKDROP_OPACITY));
        let backdrop = self
            .placement
            .placed(screen, self.popup)
            .id(child_id(&self.id, "backdrop"))
            .occlude()
            .on_mouse_down(MouseButton::Left, self.dismissal.on_press())
            .opacity(shown);
        let size = window.viewport_size();
        let window_wide = div().w(size.width).h(size.height).child(backdrop);
        let origin = point(px(0.0), px(0.0));
        layer(anchored().position(origin).child(window_wide))
            .with_priority(PRIORITY)
            .into_any_element()
    }
}

pub(crate) fn faded_in(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    entered(child_id(id, "fade"), FADE, window, cx)
}

pub(crate) fn popup_focus(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    keyed_container_focus(&child_id(id, "modal"), window, cx)
}
