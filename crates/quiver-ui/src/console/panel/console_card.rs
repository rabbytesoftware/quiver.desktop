use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{canvas, px, Bounds, Corners, Pixels};

use crate::console::panel::console_panel::ConsolePanel;
use crate::painted_window::hidden_foot::HiddenFoot;

#[derive(Clone, Default)]
pub struct ConsoleCard {
    bounds: Rc<Cell<Bounds<Pixels>>>,
    pub(super) corners: Corners<Pixels>,
    page_foot: HiddenFoot,
}

impl ConsoleCard {
    pub fn rounded(
        &self,
        corners: Corners<Pixels>,
    ) -> Self {
        Self {
            bounds: self.bounds.clone(),
            corners,
            page_foot: self.page_foot.clone(),
        }
    }

    pub fn page_foot(&self) -> HiddenFoot {
        self.page_foot.clone()
    }

    pub fn show_its_foot(&self) {
        self.page_foot.show();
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
            ..Self::default()
        }
    }

    pub(super) fn hide_its_foot_under(
        &self,
        height: Pixels,
    ) {
        match height >= self.deepest_corner() + px(ConsolePanel::RADIUS) {
            true => self.page_foot.hide(),
            false => self.page_foot.show(),
        }
    }

    pub(super) fn deepest_corner(&self) -> Pixels {
        self.corners.bottom_left.max(self.corners.bottom_right)
    }

    pub(super) fn foot(&self) -> Pixels {
        self.bounds.get().bottom()
    }

    pub(super) fn console_height(&self) -> Pixels {
        self.bounds.get().size.height.min(px(ConsolePanel::HEIGHT))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_hidden_at_its_foot_once_the_console_covers_the_corners_there() {
        let card = ConsoleCard::default().rounded(Corners {
            bottom_left: px(14.0),
            ..Corners::default()
        });
        for (height, is_hidden) in [(340.0, true), (26.0, true), (25.0, false), (0.0, false)] {
            card.hide_its_foot_under(px(height));
            assert_eq!(card.page_foot().is_hidden(), is_hidden, "{height}");
        }
    }
}
