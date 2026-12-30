use gpui::{Empty, Entity, TestAppContext, VisualTestContext};
use quiver_state::refused::RefusedPress;
use quiver_ui::{AlertNotice, AlertSight};

use super::tell_refusals_here;
use crate::model::AppModel;
use crate::views::alert_in_hand::AlertInHand;
use crate::views::starting::testing::wait_for;

pub(crate) struct Refusals {
    app: Entity<AppModel>,
    pub alert: AlertInHand,
    pub window: &'static mut VisualTestContext,
}

pub(crate) fn notice(
    title: &str,
    reason: &str,
) -> AlertNotice {
    AlertNotice {
        title: title.to_owned().into(),
        message: Some(reason.to_owned().into()),
        agree: "OK".into(),
    }
}

pub(crate) fn press(title: &str) -> RefusedPress {
    RefusedPress::saying(title.to_owned(), "No room left.".to_owned())
}

impl Refusals {
    pub fn of(
        app: &Entity<AppModel>,
        cx: &mut TestAppContext,
    ) -> Self {
        let alert = cx.update(AlertInHand::install);
        let told = app.clone();
        let (_, window) = cx.add_window_view(move |window, cx| {
            tell_refusals_here(&told, window, cx);
            Empty
        });
        Self {
            app: app.clone(),
            alert,
            window: Box::leak(Box::new(window.clone())),
        }
    }

    pub async fn is_told_alone(
        &mut self,
        title: &str,
        reason: &str,
    ) {
        is_told_alone(&self.app, &self.alert, title, reason, self.window).await;
    }
}

pub(crate) async fn is_asked_or_told(
    app: &Entity<AppModel>,
    alert: &AlertInHand,
    window: &mut VisualTestContext,
) {
    let is_open = |_: &AppModel| alert.notice().is_some() || alert.question().is_some();
    wait_for(app, window, is_open).await;
}

pub(crate) async fn is_told_alone(
    app: &Entity<AppModel>,
    alert: &AlertInHand,
    title: &str,
    reason: &str,
    window: &mut VisualTestContext,
) {
    is_asked_or_told(app, alert, window).await;
    assert_eq!(alert.notice(), Some(notice(title, reason)));
    assert_eq!(app.read_with(window, |model, _| model.toast()), None);
    alert.sight(AlertSight::Seen, window);
    assert_eq!((alert.notice(), alert.question()), (None, None));
}
