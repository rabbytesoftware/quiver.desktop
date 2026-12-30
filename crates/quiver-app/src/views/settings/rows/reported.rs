use gpui::prelude::*;
use gpui::{div, Div, SharedString};
use quiver_ui::inspect::{probe, Kind};

pub fn reported(
    control: impl IntoElement,
    id: impl Into<SharedString>,
    kind: Kind,
    label: impl Into<SharedString>,
    state: impl Into<SharedString>,
) -> Div {
    div()
        .relative()
        .child(control)
        .child(probe(id.into(), kind, label.into(), true, state.into()))
}
