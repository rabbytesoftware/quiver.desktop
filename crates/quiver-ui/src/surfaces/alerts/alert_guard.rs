use gpui::prelude::*;
use gpui::{div, AnyView, App, Context, KeyDownEvent, KeyUpEvent, KeystrokeEvent, Window};

use crate::surfaces::alerts::open_alerts::{bring_alert_forward, has_an_alert};

pub(crate) struct AlertGuard {
    view: AnyView,
}

impl AlertGuard {
    pub fn around(
        view: AnyView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                bring_alert_forward(window.window_handle().window_id(), cx);
            }
        })
        .detach();
        Self { view }
    }
}

impl Render for AlertGuard {
    fn render(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .size_full()
            .capture_key_down(|_: &KeyDownEvent, window, cx| stop_behind_an_alert(window, cx))
            .capture_key_up(|_: &KeyUpEvent, window, cx| stop_behind_an_alert(window, cx))
            .child(self.view.clone())
    }
}

pub(super) fn keep_shortcuts_from_behind_alerts(cx: &mut App) {
    cx.intercept_keystrokes(|_: &KeystrokeEvent, window, cx| stop_behind_an_alert(window, cx))
        .detach();
}

fn stop_behind_an_alert(
    window: &Window,
    cx: &mut App,
) {
    if has_an_alert(window.window_handle().window_id(), cx) {
        cx.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{actions, FocusHandle, KeyBinding, KeyUpEvent, Keystroke, TestAppContext};

    use super::*;
    use crate::surfaces::alerts::open_alert::OpenAlert;
    use crate::surfaces::alerts::open_alerts::{end_alert, keep_alert};

    actions!(alert_guard_tests, [Shortcut]);

    type Heard = Rc<RefCell<Vec<&'static str>>>;

    struct Keys {
        focus: FocusHandle,
        heard: Heard,
    }

    impl Render for Keys {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut Context<Self>,
        ) -> impl IntoElement {
            let [down, up, shortcut] = [(); 3].map(|()| self.heard.clone());
            div()
                .track_focus(&self.focus)
                .on_key_down(move |_, _, _| down.borrow_mut().push("down"))
                .on_key_up(move |_, _, _| up.borrow_mut().push("up"))
                .on_action(move |_: &Shortcut, _, _| shortcut.borrow_mut().push("shortcut"))
        }
    }

    #[gpui::test]
    fn no_key_does_anything_behind_an_alert_and_the_window_gives_way_to_it(
        cx: &mut TestAppContext
    ) {
        let heard = Heard::default();
        let keys = heard.clone();
        cx.update(|cx| {
            keep_shortcuts_from_behind_alerts(cx);
            cx.bind_keys([KeyBinding::new("ctrl-r", Shortcut, None)]);
        });
        let (_, cx) = cx.add_window_view(|window, cx| {
            let focus = cx.focus_handle();
            focus.focus(window);
            let view = cx.new(|_| Keys { focus, heard: keys });
            AlertGuard::around(view.into(), window, cx)
        });
        let press = |cx: &mut gpui::VisualTestContext| {
            cx.simulate_keystrokes("tab enter ctrl-r");
            let keystroke = Keystroke::parse("enter").unwrap();
            cx.simulate_event(KeyUpEvent { keystroke });
            heard.take()
        };
        assert_eq!(press(cx), ["down", "down", "shortcut", "up"]);

        let forward = heard.clone();
        let id = cx.update(|window, cx| {
            let id = window.window_handle().window_id();
            let alert = OpenAlert::default()
                .brought_forward_by(move || forward.borrow_mut().push("forward"));
            keep_alert(id, alert, cx);
            id
        });
        assert_eq!(press(cx), Vec::<&str>::new());
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        assert_eq!(heard.take(), ["forward"]);

        cx.update(|_, cx| end_alert(id, cx));
        assert_eq!(press(cx), ["down", "down", "shortcut", "up"]);
    }
}
