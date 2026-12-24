use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, Bounds, Pixels};

use crate::surfaces::menus::menu_place::MenuPlace;

#[derive(Clone, Default)]
pub struct OpenerBounds(Rc<Cell<Bounds<Pixels>>>);

impl OpenerBounds {
    pub fn follow(&self) -> impl IntoElement {
        let kept = self.0.clone();
        canvas(move |bounds, _, _| kept.set(bounds), |_, (), _, _| {})
            .absolute()
            .top_0()
            .left_0()
            .size_full()
    }

    pub fn place(&self) -> MenuPlace {
        MenuPlace::Under(self.0.get())
    }
}
