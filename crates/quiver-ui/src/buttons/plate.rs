use gpui::prelude::*;
use gpui::{div, relative, AnyElement, Corners, Div, Edges, Pixels, Stateful, StyleRefinement};

use crate::buttons::face::Face;

const GROUP: &str = "plated-button";
const PRESSED_INSET: f32 = 0.015;

pub(crate) struct Plate {
    pub rest: Face,
    pub hover: Face,
    pub corners: Corners<Pixels>,
    pub border: Edges<Pixels>,
    pub is_enabled: bool,
    pub children: Vec<AnyElement>,
}

impl Plate {
    pub(crate) fn under(
        self,
        button: Stateful<Div>,
    ) -> Stateful<Div> {
        let hover = self.hover;
        let is_enabled = self.is_enabled;
        let plate = self.at_rest().when(is_enabled, |plate| {
            plate
                .group_hover(GROUP, move |style| {
                    style.bg(hover.background).border_color(hover.line)
                })
                .group_active(GROUP, pressed)
        });
        button
            .group(GROUP)
            .when(is_enabled, |button| {
                button.hover(move |style| style.text_color(hover.text))
            })
            .child(plate)
    }

    pub(crate) fn on(
        self,
        button: Stateful<Div>,
    ) -> Stateful<Div> {
        let hover = self.hover;
        let is_enabled = self.is_enabled;
        self.painted(button).when(is_enabled, |button| {
            button.hover(move |style| style.bg(hover.background).text_color(hover.text))
        })
    }

    fn at_rest(self) -> Stateful<Div> {
        let whole = div()
            .id("plate")
            .debug_selector(|| "plate".into())
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0();
        self.painted(whole)
    }

    fn painted(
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
            .border_color(self.rest.line)
            .bg(self.rest.background)
            .children(self.children)
    }
}

fn pressed(style: StyleRefinement) -> StyleRefinement {
    let inset = relative(PRESSED_INSET);
    style.top(inset).left(inset).right(inset).bottom(inset)
}
