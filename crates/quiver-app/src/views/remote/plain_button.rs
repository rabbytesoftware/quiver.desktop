use gpui::prelude::*;
use gpui::{App, SharedString, Window};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::Button;

pub(super) fn plain_button(
    id: &'static str,
    label: impl Into<SharedString>,
    is_enabled: bool,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> Button {
    let label = label.into();
    Button::new(id)
        .disabled(!is_enabled)
        .label(label.clone())
        .on_click(move |_, window, cx| act(window, cx))
        .child(probe(id, Kind::Button, label, is_enabled, ""))
}
