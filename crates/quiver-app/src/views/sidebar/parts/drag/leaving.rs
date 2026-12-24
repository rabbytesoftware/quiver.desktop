use gpui::{Context, Window};

use crate::views::carried_arrow::CarriedArrow;
use crate::views::sidebar::Sidebar;

impl Sidebar {
    pub fn leave_on_page(
        &mut self,
        arrow: &CarriedArrow,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.hold_at(window.mouse_position());
        if self.is_lifted() {
            self.drag.left.take(arrow, &self.app, window, cx);
        }
    }
}
