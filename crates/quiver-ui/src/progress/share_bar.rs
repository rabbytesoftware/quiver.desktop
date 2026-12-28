use gpui::prelude::*;
use gpui::{div, px, relative, App, Hsla, Window};

const HEIGHT: f32 = 3.0;
const TRACK_OPACITY: f32 = 0.18;

#[derive(IntoElement)]
pub(crate) struct ShareBar {
    pub fraction: f32,
    pub ink: Hsla,
}

impl RenderOnce for ShareBar {
    fn render(
        self,
        _: &mut Window,
        _: &mut App,
    ) -> impl IntoElement {
        div()
            .w_full()
            .h(px(HEIGHT))
            .bg(self.ink.opacity(TRACK_OPACITY))
            .child(
                div()
                    .debug_selector(|| "progress-done".into())
                    .h_full()
                    .w(relative(self.fraction))
                    .bg(self.ink),
            )
    }
}
