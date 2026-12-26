mod toast_keyboard;

use gpui::prelude::*;
use gpui::{
    anchored, div, point, px, App, Corner, Entity, FocusHandle, IntoElement, SharedString, Window,
};
use quiver_state::i18n::en::app::CLOSE_TOAST;
use quiver_ui::inspect::{probe, Kind};
use quiver_ui::{layer, Toast};

use crate::model::{AppModel, ToastLifetime};

pub(super) use toast_keyboard::ToastKeyboard;

const ABOVE_DIALOGS: usize = 20;
const TOAST: &str = "remote.toast";
const CLOSE: &str = "remote.toast.close";

pub(super) fn toast(
    app: &Entity<AppModel>,
    close: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Option<impl IntoElement> {
    let model = app.read(cx);
    let (kind, message) = model.toast()?;
    let toast = Toast::new(kind, message.clone());
    let toast = match model.toast_lifetime()? {
        ToastLifetime::Auto => toast,
        ToastLifetime::Pinned => {
            let app = app.clone();
            toast.on_close(CLOSE, model.t(CLOSE_TOAST), close, move |_, _, cx| {
                app.update(cx, AppModel::close_pinned_toast);
            })
        }
    };
    Some(in_the_corner(toast, message, window))
}

fn in_the_corner(
    toast: Toast,
    message: SharedString,
    window: &Window,
) -> impl IntoElement {
    let size = window.viewport_size();
    let reported = probe(TOAST, Kind::Text, message, true, "");
    let shown = div().relative().child(reported).child(toast);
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
    use quiver_ui::ToastKind;

    use super::*;

    const WINDOW: f32 = 320.0;
    const HALF_A_LINE: Pixels = px(0.5);

    struct Host {
        message: SharedString,
    }

    impl Render for Host {
        fn render(
            &mut self,
            window: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let toast = Toast::new(ToastKind::Success, self.message.clone());
            let shown = in_the_corner(toast, self.message.clone(), window);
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
        assert_eq!(short.bottom_right(), corner + point(px(0.0), HALF_A_LINE));
        assert_eq!(long.bottom_right(), corner);
        assert_eq!(long.left(), px(Toast::MARGIN));
        assert!(short.left() > long.left(), "{short:?}");
        assert!(long.size.height > short.size.height * 2.0, "{long:?}");
    }
}
