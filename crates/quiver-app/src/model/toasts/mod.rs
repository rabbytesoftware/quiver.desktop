mod toast_lifetime;
mod unreadable;
mod unsaved;
mod unsaved_files;

use std::time::Duration;

use gpui::{Context, SharedString};
use quiver_ui::ToastKind;

use super::AppModel;

pub use self::toast_lifetime::ToastLifetime;

const SHOWN_FOR: Duration = Duration::from_millis(2600);

impl AppModel {
    pub fn show_toast(
        &mut self,
        kind: ToastKind,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.passing_toast = Some((kind, message.into()));
        self.end_of_toast = None;
        cx.notify();
    }

    pub fn toast_is_shown(
        &mut self,
        cx: &Context<Self>,
    ) {
        if self.end_of_toast.is_some() || self.toast_lifetime() != Some(ToastLifetime::Auto) {
            return;
        }
        self.end_of_toast = Some(cx.spawn(async move |model, cx| {
            cx.background_executor().timer(SHOWN_FOR).await;
            if model.update(cx, Self::end_toast).is_err() {
                log::debug!("the app closed while a toast was shown");
            }
        }));
    }

    pub fn toast_is_out_of_sight(&mut self) {
        self.end_of_toast = None;
    }

    fn end_toast(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.end_of_toast = None;
        if self.passing_toast.take().is_none() {
            self.unsaved_files.pop_front();
        }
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
        let unsaved = self.unsaved_files.front();
        self.passing_toast
            .clone()
            .or_else(|| Some((ToastKind::Error, unsaved?.clone())))
            .or_else(|| self.pinned_toasts.front().cloned())
    }

    pub fn toast_lifetime(&self) -> Option<ToastLifetime> {
        if self.passing_toast.is_some() || !self.unsaved_files.is_empty() {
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
        app.update(cx, |app, cx| app.toast_is_shown(cx));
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
    async fn the_time_of_a_toast_begins_when_it_is_shown(cx: &mut TestAppContext) {
        let app = demo_app(cx).await;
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
    async fn an_unsaved_file_that_was_cut_short_is_told_again_and_each_in_turn(
        cx: &mut TestAppContext
    ) {
        let app = demo_app(cx).await;
        app.update(cx, |app, cx| {
            app.pin_toast(ToastKind::Error, "stays", cx);
            for line in ["first", "second"] {
                app.show_unsaved_file(line.into(), cx);
            }
        });
        let told = |line: &str| Some((ToastKind::Error, line.to_owned().into()));
        assert_eq!(shown_after(2000, &app, cx), told("first"));
        app.update(cx, |app, cx| app.show_toast(ToastKind::Success, "now", cx));
        let now = Some((ToastKind::Success, "now".into()));
        assert_eq!(shown_after(2000, &app, cx), now);
        assert_eq!(shown_after(600, &app, cx), told("first"));
        assert_eq!(shown_after(2000, &app, cx), told("first"));
        assert_eq!(shown_after(600, &app, cx), told("second"));
        assert_eq!(shown_after(2600, &app, cx), told("stays"));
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
