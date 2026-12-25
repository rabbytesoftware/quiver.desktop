mod close;
mod toast_kind;

use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, FocusHandle, SharedString, Window};
use quiver_theme::TypeScale;

use crate::motion::glide::entered;
use crate::motion::pace::Pace;
use crate::pictures::icon::Icon;
use crate::style::active_quiver::ActiveQuiver;
use crate::style::elevation;
use crate::surfaces::edge::Edge;
use crate::text::words::words;
use close::Close;

pub use toast_kind::ToastKind;

const GAP: f32 = 10.0;
const PADDING_X: f32 = 14.0;
const PADDING_Y: f32 = 10.0;
const TEXT: f32 = 12.5;
const LINE: f32 = TypeScale::LINE * TEXT;
const ICON: f32 = 14.0;
const RADIUS: f32 = 4.0;
const RISE: f32 = 10.0;
const PACE: Pace = Pace::spring(400);

#[derive(IntoElement)]
pub struct Toast {
    kind: ToastKind,
    message: SharedString,
    close: Option<Close>,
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
            close: None,
        }
    }

    pub fn on_close(
        mut self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        focus: &FocusHandle,
        act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.close = Some(Close::new(
            id.into(),
            label.into(),
            focus.clone(),
            Rc::new(act),
            PADDING_Y + (LINE - Close::SIDE) / 2.0,
        ));
        self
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
        let clearance = self.close.as_ref().map(|_| px(Close::CLEARANCE));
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
            .shadow(elevation::toast())
            .child(Edge::around(palette.line, RADIUS))
            .text_color(palette.foreground)
            .text_size(px(TEXT))
            .line_height(px(LINE))
            .child(Icon::new(icon).size(ICON).color(colour))
            .child(
                div()
                    .min_w_0()
                    .when_some(clearance, Styled::pr)
                    .child(words(self.message)),
            )
            .when(self.close.is_some(), InteractiveElement::occlude)
            .children(self.close)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{size, Bounds, Context, Modifiers, Pixels, TestAppContext, VisualTestContext};
    use quiver_theme::gradient::Backing;
    use quiver_theme::{Mode, Tokens};

    use super::*;

    const WINDOW: f32 = 320.0;

    struct Host {
        message: SharedString,
        focus: FocusHandle,
        is_pinned: bool,
        closed: usize,
        pressed_below: usize,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _: &mut Window,
            cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let close = cx.listener(|host: &mut Self, _: &ClickEvent, _, _| host.closed += 1);
            let toast = Toast::new(ToastKind::Success, self.message.clone());
            let toast = match self.is_pinned {
                true => toast.on_close("close", "Close", &self.focus, close),
                false => toast,
            };
            let below =
                cx.listener(|host: &mut Self, _: &ClickEvent, _, _| host.pressed_below += 1);
            div()
                .id("below")
                .on_click(below)
                .flex()
                .items_start()
                .child(toast)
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
            focus: cx.update(|cx| cx.focus_handle()),
            is_pinned: false,
            closed: 0,
            pressed_below: 0,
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

    #[gpui::test]
    fn a_pinned_toast_makes_room_for_its_x_and_keeps_its_height(cx: &mut TestAppContext) {
        let plain = open("Brave is installed.".into(), cx);
        let plain = bounds_after(Toast::ENTRANCE, plain);
        let cx = open("Brave is installed.".into(), cx);
        let host = cx.update(|window, _| window.root::<Host>().flatten().unwrap());
        host.update(cx, |host, cx| {
            host.is_pinned = true;
            cx.notify();
        });
        let pinned = bounds_after(Toast::ENTRANCE, cx);
        let wider = size(plain.size.width + px(Close::CLEARANCE), plain.size.height);
        assert_eq!(pinned.size, wider);
        let x = cx.debug_bounds("close").unwrap();
        assert_eq!(x.size, size(px(18.0), px(18.0)));
        assert_eq!(x.right(), pinned.right() - px(12.0));
        let off_the_middle = f32::from(x.center().y - pinned.center().y);
        assert!(off_the_middle.abs() <= 0.5, "{off_the_middle}");
        cx.simulate_click(x.center(), Modifiers::none());
        cx.simulate_click(pinned.center(), Modifiers::none());
        let pressed = host.read_with(cx, |host, _| (host.closed, host.pressed_below));
        assert_eq!(pressed, (1, 0), "nothing under the toast is pressed");
    }
}
