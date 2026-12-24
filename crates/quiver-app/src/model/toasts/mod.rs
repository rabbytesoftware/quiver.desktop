mod unreadable;
mod unsaved;
mod unsaved_files;
mod waiting_toast;

use std::time::Duration;

use gpui::{Context, SharedString, Task};
use quiver_ui::ToastKind;

use super::AppModel;
pub(super) use waiting_toast::WaitingToast;

const SHOWN_FOR: Duration = Duration::from_millis(2600);

pub(super) struct Toast {
    kind: ToastKind,
    message: SharedString,
    at_its_end: fn(&mut AppModel),
    end: Option<Task<()>>,
}

impl AppModel {
    fn show_and_then(
        &mut self,
        kind: ToastKind,
        message: SharedString,
        at_its_end: fn(&mut Self),
        cx: &mut Context<Self>,
    ) {
        self.toast = Some(Toast {
            kind,
            message,
            at_its_end,
            end: None,
        });
        cx.notify();
    }

    pub fn toast_is_shown(
        &mut self,
        cx: &Context<Self>,
    ) {
        let Some(toast) = self.toast.as_mut().filter(|toast| toast.end.is_none()) else {
            return;
        };
        toast.end = Some(cx.spawn(async move |model, cx| {
            cx.background_executor().timer(SHOWN_FOR).await;
            if model.update(cx, Self::end_toast).is_err() {
                log::debug!("the app closed while a toast was shown");
            }
        }));
    }

    pub fn toast_is_out_of_sight(&mut self) {
        if let Some(toast) = &mut self.toast {
            toast.end = None;
        }
    }

    fn end_toast(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if let Some(toast) = self.toast.take() {
            (toast.at_its_end)(self);
        }
        self.show_waiting_toast(cx);
        cx.notify();
    }

    fn show_waiting_toast(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(toast) = self.waiting_toasts.front().cloned() else {
            return;
        };
        let leave_the_queue = |model: &mut Self| drop(model.waiting_toasts.pop_front());
        self.show_and_then(toast.kind, toast.message, leave_the_queue, cx);
    }

    pub fn show_toast(
        &mut self,
        kind: ToastKind,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.show_and_then(kind, message.into(), |_| {}, cx);
    }

    pub(super) fn show_toast_in_turn(
        &mut self,
        kind: ToastKind,
        message: String,
        cx: &mut Context<Self>,
    ) {
        let toast = WaitingToast {
            kind,
            message: message.into(),
            is_of_an_unsaved_file: false,
        };
        self.show_in_turn(toast, cx);
    }

    fn show_in_turn(
        &mut self,
        toast: WaitingToast,
        cx: &mut Context<Self>,
    ) {
        self.waiting_toasts.push_back(toast);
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
        app.update(cx, |app, cx| app.toast_is_shown(cx));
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
    fn the_time_of_a_toast_begins_when_it_is_shown(cx: &mut TestAppContext) {
        let app = demo_app(cx);
        app.update(cx, |app, cx| app.show_toast(ToastKind::Error, "unseen", cx));
        cx.executor().advance_clock(SHOWN_FOR * 2);
        cx.run_until_parked();
        let unseen = Some((ToastKind::Error, "unseen".into()));
        assert_eq!(app.read_with(cx, |app, _| app.toast()), unseen);
        assert_eq!(shown_after(2000, &app, cx), unseen);
        app.update(cx, |app, _| app.toast_is_out_of_sight());
        cx.executor().advance_clock(SHOWN_FOR);
        cx.run_until_parked();
        assert_eq!(shown_after(2000, &app, cx), unseen);
        assert_eq!(shown_after(600, &app, cx), None);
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
