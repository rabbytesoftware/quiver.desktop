use gpui::Context;
use quiver_state::refused::RefusedPress;
use quiver_ui::ToastKind;

use super::AppModel;

impl AppModel {
    pub fn refusals_are_told_in_a_window(&mut self) {
        self.has_a_window_for_refusals = true;
    }

    pub fn refuse(
        &mut self,
        press: RefusedPress,
        cx: &mut Context<Self>,
    ) {
        if !self.has_a_window_for_refusals {
            return self.pin_refusal(&press, cx);
        }
        self.refusals.add(press);
        cx.notify();
    }

    pub fn begin_the_next_refusal(&mut self) -> Option<RefusedPress> {
        self.refusals.begin_the_next()
    }

    pub fn refusal_was_told(&mut self) {
        self.refusals.was_told();
    }

    pub fn pin_refusal(
        &mut self,
        press: &RefusedPress,
        cx: &mut Context<Self>,
    ) {
        let toast = (ToastKind::Error, press.in_one_line().into());
        if self.pinned_toasts.back() != Some(&toast) {
            self.pin_toast(toast.0, toast.1, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::testing::demo_app;

    #[gpui::test]
    async fn without_a_window_a_toast_tells_a_refusal_with_its_reason_and_once(
        cx: &mut TestAppContext
    ) {
        let app = demo_app(cx).await;
        let press = |title: &str| RefusedPress::saying(title.into(), "No room left.".into());
        app.update(cx, |model, cx| {
            for title in [
                "Couldn't start Game",
                "Couldn't start Game",
                "Couldn't stop Game",
            ] {
                model.refuse(press(title), cx);
            }
            for line in [
                Some("Couldn't start Game. No room left."),
                Some("Couldn't stop Game. No room left."),
                None,
            ] {
                let told = line.map(|line| (ToastKind::Error, line.into()));
                assert_eq!(model.toast(), told);
                model.close_pinned_toast(cx);
            }
        });
    }
}
