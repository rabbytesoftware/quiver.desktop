use gpui::prelude::*;
use gpui::{anchored, div, point, px, Corner, IntoElement, SharedString, Window};
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{layer, Toast, ToastKind};

const ABOVE_DIALOGS: usize = 20;

pub(super) fn toast(
    kind: ToastKind,
    message: SharedString,
    window: &Window,
) -> impl IntoElement {
    let size = window.viewport_size();
    let reported = probe("remote.toast", Kind::Text, message.clone(), true, "");
    let shown = div()
        .relative()
        .child(Toast::new(kind, message))
        .child(reported);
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

#[cfg(test)]
mod tests {
    use gpui::{size, Bounds, Context, Pixels, TestAppContext};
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
            window: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let shown = toast(ToastKind::Success, self.message.clone(), window);
            div().size_full().child(shown)
        }
    }

    fn at_rest(
        message: &str,
        cx: &mut TestAppContext,
    ) -> Bounds<Pixels> {
        cx.update(|cx| {
            let tokens = Tokens::neutral(Mode::Light, Backing::Opaque);
            quiver_ui::install(cx, Mode::Light, Backing::Opaque, &tokens);
        });
        let host = Host {
            message: message.to_owned().into(),
        };
        let (_, cx) = cx.add_window_view(|_, _| host);
        cx.simulate_resize(size(px(WINDOW), px(WINDOW)));
        cx.executor().advance_clock(Toast::ENTRANCE);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        cx.debug_bounds("toast").unwrap()
    }

    #[gpui::test]
    fn a_long_message_wraps_and_stays_in_the_corner_of_the_window(cx: &mut TestAppContext) {
        let short = at_rest("Brave is installed.", cx);
        let long = at_rest(&"Home Lab could not be reached. ".repeat(6), cx);
        let corner = point(px(WINDOW - Toast::MARGIN), px(WINDOW - Toast::MARGIN));
        assert_eq!([short.bottom_right(), long.bottom_right()], [corner; 2]);
        assert_eq!(long.left(), px(Toast::MARGIN));
        assert!(short.left() > long.left(), "{short:?}");
        assert!(long.size.height > short.size.height * 2.0, "{long:?}");
    }
}
