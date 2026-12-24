mod unreadable;
mod unsaved;

use std::time::Duration;

use gpui::{Context, SharedString, Task};
use quiver_ui::ToastKind;

use super::AppModel;

const SHOWN_FOR: Duration = Duration::from_millis(2600);
const MOST_WAITING: usize = 5;

pub(super) struct Toast {
    kind: ToastKind,
    message: SharedString,
    _end: Task<()>,
}

impl AppModel {
    fn show_and_then(
        &mut self,
        kind: ToastKind,
        message: SharedString,
        at_its_end: fn(&mut Self),
        cx: &mut Context<Self>,
    ) {
        let end = cx.spawn(async move |model, cx| {
            cx.background_executor().timer(SHOWN_FOR).await;
            let ended = model.update(cx, |model, cx| {
                model.toast = None;
                at_its_end(model);
                model.show_waiting_toast(cx);
                cx.notify();
            });
            if ended.is_err() {
                log::debug!("the app closed while a toast was shown");
            }
        });
        self.toast = Some(Toast {
            kind,
            message,
            _end: end,
        });
        cx.notify();
    }

    fn show_waiting_toast(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some((kind, message)) = self.waiting_toasts.front().cloned() else {
            return;
        };
        let leave_the_queue = |model: &mut Self| drop(model.waiting_toasts.pop_front());
        self.show_and_then(kind, message, leave_the_queue, cx);
    }

    pub fn show_toast(
        &mut self,
        kind: ToastKind,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.show_and_then(kind, message.into(), |_| {}, cx);
    }

    pub fn show_toast_in_turn(
        &mut self,
        kind: ToastKind,
        message: String,
        cx: &mut Context<Self>,
    ) {
        if self.waiting_toasts.len() >= MOST_WAITING {
            log::warn!("too many messages wait to show each: {message:?}");
            return;
        }
        self.waiting_toasts.push_back((kind, message.into()));
        if self.toast.is_none() {
            self.show_waiting_toast(cx);
        }
    }

    pub fn toast(&self) -> Option<(ToastKind, SharedString)> {
        let toast = self.toast.as_ref()?;
        Some((toast.kind, toast.message.clone()))
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext};

    use super::*;
    use crate::demo::testing::demo_app;

    fn shown_after(
        milliseconds: u64,
        app: &Entity<AppModel>,
        cx: &mut TestAppContext,
    ) -> Option<(ToastKind, SharedString)> {
        cx.executor()
            .advance_clock(Duration::from_millis(milliseconds));
        cx.run_until_parked();
        app.read_with(cx, |app, _| app.toast())
    }

    #[gpui::test]
    fn a_new_toast_takes_the_place_of_the_one_shown_and_gets_its_whole_time(
        cx: &mut TestAppContext
    ) {
        let app = demo_app(cx);
        app.update(cx, |app, cx| {
            app.show_toast(ToastKind::Success, "first", cx)
        });
        assert_eq!(
            shown_after(2000, &app, cx),
            Some((ToastKind::Success, "first".into()))
        );
        app.update(cx, |app, cx| app.show_toast(ToastKind::Error, "second", cx));
        assert_eq!(
            shown_after(2000, &app, cx),
            Some((ToastKind::Error, "second".into()))
        );
        assert_eq!(shown_after(600, &app, cx), None);
    }

    #[gpui::test]
    fn no_more_toasts_than_the_limit_wait_their_turn(cx: &mut TestAppContext) {
        let app = demo_app(cx);
        let waiting = app.update(cx, |app, cx| {
            for number in 0..=MOST_WAITING {
                app.show_toast_in_turn(ToastKind::Error, number.to_string(), cx);
            }
            app.waiting_toasts.clone()
        });
        let wanted: Vec<_> = (0..MOST_WAITING)
            .map(|number| (ToastKind::Error, SharedString::from(number.to_string())))
            .collect();
        assert_eq!(waiting, wanted);
    }

    #[gpui::test]
    fn a_toast_that_waited_its_turn_and_was_cut_short_comes_again(cx: &mut TestAppContext) {
        let app = demo_app(cx);
        app.update(cx, |app, cx| {
            for line in ["first", "second"] {
                app.show_toast_in_turn(ToastKind::Error, line.into(), cx);
            }
        });
        let first = Some((ToastKind::Error, "first".into()));
        assert_eq!(shown_after(2000, &app, cx), first);
        app.update(cx, |app, cx| app.show_toast(ToastKind::Success, "now", cx));
        let now = Some((ToastKind::Success, "now".into()));
        assert_eq!(shown_after(2000, &app, cx), now);
        assert_eq!(shown_after(600, &app, cx), first);
        assert_eq!(shown_after(2000, &app, cx), first);
        let second = Some((ToastKind::Error, "second".into()));
        assert_eq!(shown_after(600, &app, cx), second);
        assert_eq!(shown_after(2600, &app, cx), None);
    }
}
