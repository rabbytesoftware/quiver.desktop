use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{Bounds, DispatchPhase, Hitbox, HitboxBehavior, MouseMoveEvent, Pixels, Window};

const KEPT: &str = "tip-place";

#[derive(Clone, Default)]
pub(crate) struct TipPlace {
    hitbox: Rc<RefCell<Option<Hitbox>>>,
    has_ended: Rc<Cell<bool>>,
}

impl TipPlace {
    pub(crate) fn kept(window: &mut Window) -> Self {
        window.with_global_id(KEPT.into(), |id, window| {
            window.with_element_state(id, |kept: Option<Self>, _| {
                let place = kept.unwrap_or_default();
                (place.clone(), place)
            })
        })
    }

    pub(crate) fn move_to(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        self.hitbox.replace(Some(hitbox));
    }

    pub(crate) fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.hitbox.borrow().as_ref().map(|hitbox| hitbox.bounds)
    }

    pub(crate) fn end_until_the_pointer_left(&self) {
        self.has_ended.set(true);
    }

    pub(crate) fn begin_again_once_the_pointer_left(
        self,
        window: &mut Window,
    ) {
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, _| {
            if phase == DispatchPhase::Capture && !self.has_the_pointer(window) {
                self.has_ended.set(false);
            }
        });
    }

    pub(crate) fn wants_its_tip(
        &self,
        window: &Window,
    ) -> bool {
        !self.has_ended.get() && self.has_the_pointer(window)
    }

    pub(crate) fn has_the_pointer(
        &self,
        window: &Window,
    ) -> bool {
        self.hitbox
            .borrow()
            .as_ref()
            .is_some_and(|hitbox| hitbox.is_hovered(window))
    }
}
