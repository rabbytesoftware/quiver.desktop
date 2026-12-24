use gpui::prelude::*;
use gpui::{
    div, AnyView, App, Context, FocusHandle, KeyDownEvent, KeyUpEvent, KeystrokeEvent, Window,
};

use crate::surfaces::alerts::open_alerts::{bring_alert_forward, has_an_alert, observe_alerts};

pub(crate) struct AlertGuard {
    view: AnyView,
    left_at: Option<FocusHandle>,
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
        observe_alerts(window, cx, |guard, window, cx| {
            guard.keep_the_focus(window, cx);
            guard.give_the_focus_back(window, cx);
        })
        .detach();
        Self {
            view,
            left_at: None,
        }
    }

    fn keep_the_focus(
        &mut self,
        window: &mut Window,
        cx: &App,
    ) {
        if !has_an_alert(window.window_handle().window_id(), cx) {
            return;
        }
        if let Some(focused) = window.focused(cx) {
            self.left_at = Some(focused);
            window.blur();
        }
    }

    fn give_the_focus_back(
        &mut self,
        window: &mut Window,
        cx: &App,
    ) {
        if has_an_alert(window.window_handle().window_id(), cx) {
            return;
        }
        let left_at = self.left_at.take();
        if let Some(left_at) = left_at.filter(|_| window.focused(cx).is_none()) {
            window.focus(&left_at);
        }
    }
}

impl Render for AlertGuard {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.keep_the_focus(window, cx);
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

    #[gpui::test]
    fn the_focus_returns_after_an_alert_unless_its_answer_moved_it(cx: &mut TestAppContext) {
        let [before, during, after] = cx.update(|cx| [(); 3].map(|()| cx.focus_handle()));
        let keys = Keys {
            focus: before.clone(),
            heard: Heard::default(),
        };
        let (_, cx) = cx.add_window_view(|window, cx| {
            before.focus(window);
            let view = cx.new(|_| keys);
            AlertGuard::around(view.into(), window, cx)
        });
        let id = cx.update(|window, _| window.window_handle().window_id());
        let focused = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, cx| window.focused(cx))
        };
        for (asked_for, moved_to, expected) in [
            (None, None, &before),
            (Some(&during), None, &during),
            (None, Some(&after), &after),
        ] {
            cx.update(|_, cx| keep_alert(id, OpenAlert::default(), cx));
            assert_eq!(focused(cx), None);
            cx.update(|window, _| asked_for.map(|focus| focus.focus(window)));
            assert_eq!(focused(cx), None);
            cx.update(|window, cx| {
                end_alert(id, cx);
                if let Some(focus) = moved_to {
                    focus.focus(window);
                }
            });
            assert_eq!(focused(cx).as_ref(), Some(expected));
        }
    }
}
