mod passing_toast;
mod toast_lifetime;
mod unreadable;
mod unsaved;

use std::time::Duration;

use gpui::{Context, SharedString};
use quiver_ui::ToastKind;

use super::AppModel;

pub(super) use self::passing_toast::PassingToast;
pub use self::toast_lifetime::ToastLifetime;

const SHOWN_FOR: Duration = Duration::from_millis(2600);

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
                model.passing_toast = None;
                cx.notify();
            });
            if ended.is_err() {
                log::debug!("the app closed while a toast was shown");
            }
        });
        self.passing_toast = Some(PassingToast {
            kind,
            message: message.into(),
            _end: end,
        });
        cx.notify();
    }

    pub fn pin_toast(
        &mut self,
        kind: ToastKind,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.pinned_toasts.push_back((kind, message.into()));
        cx.notify();
    }

    pub fn close_pinned_toast(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.toast_lifetime() != Some(ToastLifetime::Pinned) {
            return;
        }
        self.pinned_toasts.pop_front();
        cx.notify();
    }

    pub fn toast(&self) -> Option<(ToastKind, SharedString)> {
        match &self.passing_toast {
            Some(toast) => Some((toast.kind, toast.message.clone())),
            None => self.pinned_toasts.front().cloned(),
        }
    }

    pub fn toast_lifetime(&self) -> Option<ToastLifetime> {
        if self.passing_toast.is_some() {
            return Some(ToastLifetime::Auto);
        }
        self.pinned_toasts.front().map(|_| ToastLifetime::Pinned)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext};

    use super::*;
    use crate::demo::testing::demo_app;

    const A_LONG_TIME: u64 = 60_000;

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
    async fn a_new_toast_takes_the_place_of_the_one_shown_and_gets_its_whole_time(
        cx: &mut TestAppContext
    ) {
        let app = demo_app(cx).await;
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
    async fn a_pinned_toast_stays_until_it_is_closed_and_comes_back_from_under_another(
        cx: &mut TestAppContext
    ) {
        let app = demo_app(cx).await;
        app.update(cx, |app, cx| {
            for line in ["first", "second"] {
                app.pin_toast(ToastKind::Error, line, cx);
            }
        });
        let told = |line: &str| Some((ToastKind::Error, line.to_owned().into()));
        assert_eq!(shown_after(A_LONG_TIME, &app, cx), told("first"));
        app.update(cx, |app, cx| app.show_toast(ToastKind::Success, "now", cx));
        let now = Some((ToastKind::Success, "now".into()));
        assert_eq!(shown_after(2000, &app, cx), now);
        app.update(cx, AppModel::close_pinned_toast);
        assert_eq!(shown_after(600, &app, cx), told("first"), "it was covered");
        app.update(cx, AppModel::close_pinned_toast);
        assert_eq!(shown_after(A_LONG_TIME, &app, cx), told("second"));
        app.update(cx, AppModel::close_pinned_toast);
        assert_eq!(shown_after(0, &app, cx), None);
    }

    #[gpui::test]
    async fn the_toast_that_is_shown_says_how_long_it_stays(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
        let lifetime = |cx: &TestAppContext| app.read_with(cx, |app, _| app.toast_lifetime());
        assert_eq!(lifetime(cx), None);
        app.update(cx, |app, cx| app.pin_toast(ToastKind::Error, "stays", cx));
        assert_eq!(lifetime(cx), Some(ToastLifetime::Pinned));
        app.update(cx, |app, cx| app.show_toast(ToastKind::Error, "goes", cx));
        assert_eq!(lifetime(cx), Some(ToastLifetime::Auto));
    }
}
