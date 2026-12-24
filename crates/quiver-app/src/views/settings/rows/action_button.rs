use gpui::prelude::*;
use gpui::{App, SharedString, Window};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{Button, Icon, IconName};

const ICON: f32 = 16.0;

pub fn action_button(
    id: impl Into<SharedString>,
    icon: IconName,
    label: impl Into<SharedString>,
    is_enabled: bool,
    act: impl Fn(&mut Window, &mut App) + 'static,
) -> Button {
    let (id, label) = (id.into(), label.into());
    Button::new(id.clone())
        .disabled(!is_enabled)
        .child(Icon::new(icon).size(ICON))
        .label(label.clone())
        .on_click(move |_, window, cx| act(window, cx))
        .child(probe(id, Kind::Button, label, is_enabled, ""))
}
