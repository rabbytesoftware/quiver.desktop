use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Bounds, Hitbox, HitboxBehavior, Pixels, Window};

const KEPT: &str = "tip-place";

#[derive(Clone, Default)]
pub(crate) struct TipPlace {
    hitbox: Rc<RefCell<Option<Hitbox>>>,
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
