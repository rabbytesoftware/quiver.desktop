mod toast_kind;

use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, App, SharedString, Window};

use crate::motion::glide::entered;
use crate::motion::pace::Pace;
use crate::pictures::icon::Icon;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;

pub use toast_kind::ToastKind;

const GAP: f32 = 10.0;
const PADDING_X: f32 = 14.0;
const PADDING_Y: f32 = 10.0;
const TEXT: f32 = 12.5;
const ICON: f32 = 14.0;
const RADIUS: f32 = 4.0;
const RISE: f32 = 10.0;
const PACE: Pace = Pace::spring(400);

#[derive(IntoElement)]
pub struct Toast {
    kind: ToastKind,
    message: SharedString,
}

impl Toast {
    pub const MARGIN: f32 = 20.0;
    pub const ENTRANCE: Duration = PACE.span;

    pub fn new(
        kind: ToastKind,
        message: impl Into<SharedString>,
    ) -> Self {
        Self {
            kind,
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
        let (icon, colour) = self.kind.sign(&palette);
        let entered = entered("toast-entrance", PACE, window, cx);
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
            .child(Icon::new(icon).size(ICON).color(colour))
            .child(div().min_w_0().child(self.message))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{size, Bounds, Context, Pixels, TestAppContext, VisualTestContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    const WINDOW: f32 = 320.0;

    struct Host {
        message: SharedString,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            div()
                .flex()
                .items_start()
                .child(Toast::new(ToastKind::Success, self.message.clone()))
        }
    }

    fn open(
        message: String,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(|cx| {
            let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
            crate::install(cx, Mode::Light, Backing::Opaque, &tokens);
        });
        let host = Host {
            message: message.into(),
        };
        let (_, cx) = cx.add_window_view(|_, _| host);
        cx.simulate_resize(size(px(WINDOW), px(WINDOW)));
        cx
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
        let cx = open("Brave is installed.".into(), cx);
        let first = bounds_after(Duration::ZERO, cx);
        assert_eq!(first.origin.y, px(RISE));
        let last = bounds_after(Toast::ENTRANCE, cx);
        assert_eq!(last.origin.y, px(0.0));
    }

    #[gpui::test]
    fn a_long_message_wraps_at_the_width_the_window_leaves(cx: &mut TestAppContext) {
        let widest = px(WINDOW - 2.0 * Toast::MARGIN);
        let short = open("Brave is installed.".into(), cx);
        let short = bounds_after(Toast::ENTRANCE, short);
        assert!(short.size.width < widest, "{short:?}");
        let long = open("Home Lab could not be reached. ".repeat(6), cx);
        let long = bounds_after(Toast::ENTRANCE, long);
        assert_eq!(long.size.width, widest);
        assert!(long.size.height > short.size.height, "{long:?}");
    }
}
