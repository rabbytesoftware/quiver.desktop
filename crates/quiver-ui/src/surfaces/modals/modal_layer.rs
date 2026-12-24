use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    anchored, black, div, point, px, Animation, AnimationExt, AnyElement, App, ElementId,
    FocusHandle, MouseButton, Window,
};

use crate::style::ids::child_id;
use crate::surfaces::layers::layer::layer;
use crate::surfaces::modals::dismissal::Dismissal;
use crate::surfaces::modals::open_modal::OpenModal;
use crate::surfaces::modals::open_modals;
use crate::surfaces::modals::placement::Placement;

pub(crate) const ENTER: Duration = Duration::from_millis(200);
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
        let popup = popup_focus(&self.id, window, cx);
        open_modals::record(OpenModal::new(popup, self.first), window, cx);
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
            .with_animation(
                child_id(&self.id, "fade"),
                Animation::new(ENTER),
                |backdrop, shown| backdrop.opacity(shown),
            );
        let size = window.viewport_size();
        let window_wide = div().w(size.width).h(size.height).child(backdrop);
        let origin = point(px(0.0), px(0.0));
        layer(anchored().position(origin).child(window_wide))
            .with_priority(PRIORITY)
            .into_any_element()
    }
}

pub(crate) fn popup_focus(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let popup = window.use_keyed_state(child_id(id, "modal"), cx, open_modals::new_popup);
    popup.read(cx).clone()
}
