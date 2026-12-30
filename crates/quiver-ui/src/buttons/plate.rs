use gpui::prelude::*;
use gpui::{div, AnyElement, Corners, Div, Edges, Pixels, Stateful};

use crate::buttons::face::Face;

pub(crate) struct Plate {
    pub face: Face,
    pub corners: Corners<Pixels>,
    pub border: Edges<Pixels>,
    pub children: Vec<AnyElement>,
}

impl Plate {
    pub(crate) fn under(
        self,
        button: Stateful<Div>,
    ) -> Stateful<Div> {
        let whole = div()
            .id("plate")
            .debug_selector(|| "plate".into())
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0();
        button.child(self.on(whole))
    }

    pub(crate) fn on(
        self,
        element: Stateful<Div>,
    ) -> Stateful<Div> {
        element
            .rounded_tl(self.corners.top_left)
            .rounded_tr(self.corners.top_right)
            .rounded_bl(self.corners.bottom_left)
            .rounded_br(self.corners.bottom_right)
            .border_t(self.border.top)
            .border_r(self.border.right)
            .border_b(self.border.bottom)
            .border_l(self.border.left)
            .border_color(self.face.line)
            .bg(self.face.background)
            .children(self.children)
    }
}
