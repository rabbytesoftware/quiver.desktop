use gpui::prelude::*;
use gpui::{anchored, div, point, px, Corner, IntoElement, SharedString, Window};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{layer, Toast};

const ABOVE_DIALOGS: usize = 20;

pub fn toast(
    message: SharedString,
    window: &Window,
) -> impl IntoElement {
    let size = window.viewport_size();
    let reported = probe("remote.toast", Kind::Text, message.clone(), true, "");
    let shown = div().relative().child(Toast::new(message)).child(reported);
    let margin = px(Toast::MARGIN);
    let corner = point(size.width - margin, size.height - margin);
    layer(
        anchored()
            .anchor(Corner::BottomRight)
            .position(corner)
            .child(shown),
    )
    .with_priority(ABOVE_DIALOGS)
}
