use gpui::prelude::*;
use gpui::{anchored, div, point, px, App, Corner, IntoElement, Window};
use quiver_state::remote::ToastStack;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{layer, Toast};

const FROM_EDGE: f32 = 20.0;
const GAP: f32 = 8.0;
const ABOVE_DIALOGS: usize = 20;

pub fn toasts(
    stack: &ToastStack,
    window: &Window,
    _: &App,
) -> impl IntoElement {
    let size = window.viewport_size();
    let shown = stack.toasts().iter().map(|toast| {
        let reported = probe(
            format!("remote.toast.{}", toast.id),
            Kind::Text,
            toast.message.clone(),
            true,
            "",
        );
        div()
            .relative()
            .child(Toast::new(toast.message.clone()))
            .child(reported)
    });
    let column = div()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(GAP))
        .children(shown);
    let corner = point(size.width - px(FROM_EDGE), size.height - px(FROM_EDGE));
    layer(
        anchored()
            .anchor(Corner::BottomRight)
            .position(corner)
            .child(column),
    )
    .with_priority(ABOVE_DIALOGS)
}
