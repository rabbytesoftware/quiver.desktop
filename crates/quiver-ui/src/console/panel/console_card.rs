use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, px, Bounds, Corners, Pixels};

use crate::console::panel::console_panel::ConsolePanel;

#[derive(Clone, Default)]
pub struct ConsoleCard {
    bounds: Rc<Cell<Bounds<Pixels>>>,
    pub(super) corners: Corners<Pixels>,
}

impl ConsoleCard {
    pub fn rounded(
        &self,
        corners: Corners<Pixels>,
    ) -> Self {
        Self {
            bounds: self.bounds.clone(),
            corners,
        }
    }

    pub fn measured(&self) -> impl IntoElement {
        let kept = self.bounds.clone();
        canvas(move |bounds, _, _| kept.set(bounds), |_, (), _, _| {})
            .absolute()
            .inset_0()
    }

    #[cfg(test)]
    pub(super) fn standing_at(bounds: Bounds<Pixels>) -> Self {
        Self {
            bounds: Rc::new(Cell::new(bounds)),
            corners: Corners::default(),
        }
    }

    pub(super) fn foot(&self) -> Pixels {
        self.bounds.get().bottom()
    }

    pub(super) fn console_height(&self) -> Pixels {
        self.bounds.get().size.height.min(px(ConsolePanel::HEIGHT))
    }
}
