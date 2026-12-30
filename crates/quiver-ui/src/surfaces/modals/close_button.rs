use gpui::prelude::*;
use gpui::{div, px, Div, ElementId};

use crate::buttons::icon_button::IconButton;
use crate::buttons::icon_button_look::IconButtonLook;
use crate::pictures::icon_name::IconName;
use crate::style::ids::child_id;
use crate::surfaces::modals::dismissal::Dismissal;

pub(crate) fn close_button(
    id: &ElementId,
    dismissal: &Dismissal,
) -> IconButton {
    IconButton::new(child_id(id, "close"), IconName::X)
        .look(IconButtonLook::Dialog)
        .on_click(dismissal.on_click())
}

pub(crate) fn in_the_corner(
    button: IconButton,
    right: f32,
    top: f32,
) -> Div {
    div().absolute().right(px(right)).top(px(top)).child(button)
}
