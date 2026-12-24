use gpui::prelude::*;
use gpui::{div, px, Context, Div, Window};
use quiver_state::first_launch::{CardPointer, InstallFrom};
use quiver_state::shell::SidebarSide;

use super::drag::end_listener;
use crate::views::carried_arrow::CarriedArrow;
use crate::views::first_launch::library_slot;
use crate::views::sidebar::{footer, header, modes, search, Sidebar};

const RESTING: f32 = 0.38;

impl Sidebar {
    pub(in crate::views::sidebar) fn is_resting(
        &self,
        cx: &Context<Self>,
    ) -> bool {
        !self.app.read(cx).first_launch.is_over()
    }

    fn carried_card(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> CardPointer {
        let shell = &self.app.read(cx).shell;
        let whole = window.viewport_size().width;
        let own = px(shell.shown_width(f64::from(f32::from(whole))) as f32);
        let x = window.mouse_position().x;
        let sidebar = match shell.sidebar_side {
            SidebarSide::Left => px(0.0)..own,
            SidebarSide::Right => whole - own..whole,
        };
        match sidebar.contains(&x) {
            true => CardPointer::DraggingOverSidebar,
            false => CardPointer::Dragging,
        }
    }

    pub(in crate::views::sidebar) fn at_first_launch(
        &self,
        area: Div,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let slot = library_slot(&self.app, self.carried_card(window, cx), cx);
        let app = self.app.clone();
        area.on_drop(move |_: &CarriedArrow, _, cx| {
            app.update(cx, |app, cx| app.install_quiver(InstallFrom::Drop, cx));
        })
        .child(resting(header::header(self, window, cx)))
        .child(resting(search::search(self, cx)))
        .child(resting(modes::modes(self, window, cx)))
        .child(div().flex_1().min_h_0().child(slot))
        .child(resting(footer::footer(self, window, cx)))
        .child(end_listener(cx.entity()))
    }
}

fn resting(controls: Div) -> Div {
    div().flex_none().opacity(RESTING).child(controls)
}
