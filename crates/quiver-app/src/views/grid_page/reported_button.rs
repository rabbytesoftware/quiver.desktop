use gpui::prelude::*;
use gpui::{App, SharedString};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Button;

pub(super) fn reported_button(
    id: String,
    label: String,
    act: impl Fn(&mut App) + 'static,
) -> Button {
    Button::new(SharedString::from(id.clone()))
        .label(label.clone())
        .child(probe(id, Kind::Button, label, true, ""))
        .on_click(move |_, _, cx| act(cx))
}
