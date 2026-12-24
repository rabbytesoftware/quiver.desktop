use gpui::prelude::*;
use gpui::{div, px, App, SharedString, Window};

use crate::motion::glide::entered;
use crate::motion::pace::Pace;
use crate::pictures::icon::Icon;
use crate::pictures::icon_name::IconName;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;

const GAP: f32 = 10.0;
const PADDING_X: f32 = 14.0;
const PADDING_Y: f32 = 10.0;
const TEXT: f32 = 12.5;
const ICON: f32 = 14.0;
const RADIUS: f32 = 4.0;
const RISE: f32 = 10.0;
const ENTRANCE: Pace = Pace::spring(400);

#[derive(IntoElement)]
pub struct Toast {
    message: SharedString,
}

impl Toast {
    pub const MARGIN: f32 = 20.0;

    pub fn new(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl RenderOnce for Toast {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let palette = cx.quiver().palette;
        let entered = entered("toast-entrance", ENTRANCE, window, cx);
        let room = window.viewport_size().width - px(2.0 * Self::MARGIN);
        div()
            .debug_selector(|| "toast".into())
            .relative()
            .top(px(RISE * (1.0 - entered)))
            .opacity(entered.min(1.0))
            .max_w(room)
            .flex()
            .items_center()
            .gap(px(GAP))
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .rounded(px(RADIUS))
            .bg(palette.card)
            .shadow(elevation::toast(palette.line))
            .text_color(palette.foreground)
            .text_size(px(TEXT))
            .child(Icon::new(IconName::Check).size(ICON))
            .child(div().min_w_0().child(self.message))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{Bounds, Context, Pixels, TestAppContext, VisualTestContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    struct Host;

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            div().child(Toast::new("Brave is installed."))
        }
    }

    fn bounds_after(
        time: Duration,
        cx: &mut VisualTestContext,
    ) -> Bounds<Pixels> {
        cx.executor().advance_clock(time);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        cx.debug_bounds("toast").unwrap()
    }

    #[gpui::test]
    fn a_toast_rises_into_its_place(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
            crate::install(cx, Mode::Light, Backing::Opaque, &tokens);
        });
        let (_, cx) = cx.add_window_view(|_, _| Host);
        let first = bounds_after(Duration::ZERO, cx);
        assert_eq!(first.origin.y, px(RISE));
        let last = bounds_after(ENTRANCE.span, cx);
        assert_eq!(last.origin.y, px(0.0));
    }
}
