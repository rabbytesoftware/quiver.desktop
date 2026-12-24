use gpui::prelude::*;
use gpui::{div, relative, AnyElement, Div};

const ROOM_ABOVE: f32 = 1.0;
const ROOM_BELOW: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Placement {
    Dialog,
    Right,
    Left,
    Top,
    Bottom,
}

impl Placement {
    pub(crate) fn placed(
        self,
        screen: Div,
        popup: AnyElement,
    ) -> Div {
        match self {
            Self::Dialog => screen
                .flex_col()
                .items_center()
                .child(spacer(ROOM_ABOVE))
                .child(centred(popup))
                .child(spacer(ROOM_BELOW)),
            Self::Right => screen.justify_end().child(popup),
            Self::Left => screen.justify_start().child(popup),
            Self::Top => screen.flex_col().justify_start().child(popup),
            Self::Bottom => screen.flex_col().justify_end().child(popup),
        }
    }
}

fn centred(popup: AnyElement) -> Div {
    div()
        .w_full()
        .flex()
        .justify_center()
        .min_h_0()
        .child(popup)
}

fn spacer(share: f32) -> Div {
    let mut spacer = div().flex_basis(relative(0.0)).w_full().min_h_0();
    spacer.style().flex_grow = Some(share);
    spacer
}
