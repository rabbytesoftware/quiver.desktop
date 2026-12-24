use gpui::Context;
use quiver_state::remote::flows::{add, remove, rename};
use quiver_state::remote::{AddSubmission, ConnectionOutcome};

use super::RemoteView;
use crate::bridge::spawn_action;
use crate::model::close_modal;

pub(super) const ADD_MODAL: &str = "remote-add";
pub(super) const RENAME_MODAL: &str = "remote-rename";
pub(super) const REMOVE_MODAL: &str = "remote-remove";

impl RemoteView {
    fn finish(
        &mut self,
        outcome: ConnectionOutcome,
        name: &str,
        modal: &str,
        cx: &mut Context<Self>,
    ) {
        if outcome.closes_dialog() {
            close_modal(cx, modal);
        }
        self.app
            .update(cx, |m, cx| m.report_connection(&outcome, name, cx));
        cx.notify();
    }

    pub(super) fn connect(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
    ) {
        self.app.update(cx, |app, cx| app.go_to_host(id, cx));
    }

    pub(crate) fn add(
        &mut self,
        submission: AddSubmission,
        cx: &mut Context<Self>,
    ) {
        self.add_busy = true;
        let (backend, handle) = {
            let m = self.app.read(cx);
            (m.services.backend.clone(), m.handle().clone())
        };
        let name = submission.name.clone();
        spawn_action(
            cx,
            &handle,
            async move { add(backend.as_ref(), &submission).await },
            move |this: &mut Self, outcome, cx| {
                this.add_busy = false;
                this.finish(outcome, &name, ADD_MODAL, cx);
            },
        );
        cx.notify();
    }

    pub(crate) fn rename(
        &mut self,
        id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let (backend, handle) = {
            let m = self.app.read(cx);
            (m.services.backend.clone(), m.handle().clone())
        };
        let new_name = name.clone();
        spawn_action(
            cx,
            &handle,
            async move { rename(backend.as_ref(), &id, &name).await },
            move |this: &mut Self, outcome, cx| this.finish(outcome, &new_name, RENAME_MODAL, cx),
        );
    }

    pub(crate) fn remove(
        &mut self,
        id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let (backend, saved, handle) = {
            let m = self.app.read(cx);
            (
                m.services.backend.clone(),
                m.services.saved.clone(),
                m.handle().clone(),
            )
        };
        spawn_action(
            cx,
            &handle,
            async move { remove(backend.as_ref(), &saved, &id).await },
            move |this: &mut Self, outcome, cx| this.finish(outcome, &name, REMOVE_MODAL, cx),
        );
    }
}

#[cfg(test)]
mod tests {
    use gpui::{AppContext, TestAppContext};
    use quiver_state::domain::LOCAL_CONNECTION_ID;
    use quiver_ui::ToastKind;

    use super::*;
    use crate::views::remote::testing::{app_with_lab, arrived, LAB};
    use crate::views::starting::testing::{core_app, wait_for};

    #[gpui::test]
    async fn a_connection_that_stays_is_reported_as_a_failure(cx: &mut TestAppContext) {
        let (app, _core) = core_app(cx).await;
        let view = cx.new(|cx| RemoteView::new(app.clone(), cx));
        view.update(cx, |view, cx| {
            view.remove(LOCAL_CONNECTION_ID.into(), "This computer".into(), cx);
        });
        wait_for(&app, cx, |model| model.toast().is_some()).await;
        let kind = app.read_with(cx, |model, _| model.toast().map(|(kind, _)| kind));
        assert_eq!(kind, Some(ToastKind::Error));
    }

    #[gpui::test]
    async fn the_page_goes_to_a_host_as_the_sidebar_does(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        let view = cx.new(|cx| RemoteView::new(app.clone(), cx));
        view.update(cx, |view, cx| {
            view.connect(LAB, cx);
            view.connect(LAB, cx);
        });
        let shown = app.read_with(cx, |app, _| {
            app.crossing.read(|crossing| crossing.shown().to_owned())
        });
        assert_eq!(shown, LAB);
        arrived(&app, cx).await;
        assert_eq!(backend.call_count("switch_connection lab"), 1);
    }
}
