use std::time::Duration;

use gpui::{Context, SharedString, Task};
use quiver_ui::ToastKind;

use super::AppModel;

const SHOWN_FOR: Duration = Duration::from_millis(2600);

pub(super) struct Toast {
    kind: ToastKind,
    message: SharedString,
    _end: Task<()>,
}

impl AppModel {
    pub fn show_toast(
        &mut self,
        kind: ToastKind,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let end = cx.spawn(async move |model, cx| {
            cx.background_executor().timer(SHOWN_FOR).await;
            let ended = model.update(cx, |model, cx| {
                model.toast = None;
                if let Some((kind, message)) = model.waiting_toasts.pop_front() {
                    model.show_toast(kind, message, cx);
                }
                cx.notify();
            });
            if ended.is_err() {
                log::debug!("the app closed while a toast was shown");
            }
        });
        self.toast = Some(Toast {
            kind,
            message: message.into(),
            _end: end,
        });
        cx.notify();
    }

    pub(super) fn show_toast_in_turn(
        &mut self,
        kind: ToastKind,
        message: String,
        cx: &mut Context<Self>,
    ) {
        match self.toast {
            Some(_) => self.waiting_toasts.push_back((kind, message.into())),
            None => self.show_toast(kind, message, cx),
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
}
