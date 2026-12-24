//! What the Remote screen does: each flow runs on the tokio runtime and its outcome comes back as a
//! toast (and, for the successes, closes the dialog that asked).

use gpui::{App, Context, Entity};
use quiver_state::remote::flows::{add, connect, remove, rename};
use quiver_state::remote::{toast_for, AddSubmission, ConnectionOutcome};
use quiver_ui::ToastKind;

use super::RemoteView;
use crate::bridge::spawn_action;
use crate::model::{close_modal, AppModel};

pub(super) const ADD_MODAL: &str = "remote-add";
pub(super) const RENAME_MODAL: &str = "remote-rename";
pub(super) const REMOVE_MODAL: &str = "remote-remove";

/// The Remote dialogs the command palette closes when it opens (`CLOSE_OTHER_OVERLAYS`).
pub(super) const DIALOGS: [&str; 3] = [ADD_MODAL, RENAME_MODAL, REMOVE_MODAL];

fn report(
    model: &mut AppModel,
    outcome: &ConnectionOutcome,
    name: &str,
    cx: &mut Context<AppModel>,
) {
    let kind = match outcome.has_failed() {
        true => ToastKind::Error,
        false => ToastKind::Success,
    };
    let message = toast_for(&model.translator, outcome, name);
    model.show_toast(kind, message, cx);
}

pub(crate) fn connect_to(
    app: &Entity<AppModel>,
    id: String,
    name: String,
    cx: &mut App,
) {
    app.update(cx, |m, cx| {
        let (backend, connections, status, handle) = (
            m.services.backend.clone(),
            m.services.connections.clone(),
            m.services.status.clone(),
            m.handle().clone(),
        );
        spawn_action(
            cx,
            &handle,
            async move { connect(backend.as_ref(), &connections, &id, || status.status()).await },
            move |m: &mut AppModel, outcome, cx| {
                report(m, &outcome, &name, cx);
            },
        );
    });
}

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
        self.app.update(cx, |m, cx| report(m, &outcome, name, cx));
        cx.notify();
    }

    pub(super) fn connect(
        &mut self,
        id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        connect_to(&self.app.clone(), id, name, cx);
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
    use quiver_state::domain::{ConnectionStatus, LOCAL_CONNECTION_ID};
    use quiver_state::remote::AddressProblem;

    use super::*;
    use crate::views::starting::testing::{core_app, wait_for};

    #[gpui::test]
    fn the_sign_of_a_toast_says_how_it_went(cx: &mut TestAppContext) {
        use ConnectionOutcome as O;
        let connected = |status| O::Connected { status };
        let (app, _core) = core_app(cx);
        for (outcome, expected) in [
            (connected(ConnectionStatus::Ready), ToastKind::Success),
            (connected(ConnectionStatus::Starting), ToastKind::Success),
            (connected(ConnectionStatus::Disconnected), ToastKind::Error),
            (O::ConnectFailed, ToastKind::Error),
            (O::Refused(AddressProblem::Unreachable), ToastKind::Error),
            (O::Added, ToastKind::Success),
            (O::AddFailed, ToastKind::Error),
            (O::Renamed, ToastKind::Success),
            (O::RenameFailed, ToastKind::Error),
            (O::Removed, ToastKind::Success),
            (O::RemoveFailed, ToastKind::Error),
        ] {
            app.update(cx, |model, cx| {
                report(model, &outcome, "Home Lab", cx);
                let message = toast_for(&model.translator, &outcome, "Home Lab");
                assert_eq!(model.toast(), Some((expected, message.into())));
            });
        }
    }

    async fn sign_after(
        act: impl FnOnce(&Entity<AppModel>, &mut TestAppContext),
        cx: &mut TestAppContext,
    ) -> Option<ToastKind> {
        let (app, _core) = core_app(cx);
        act(&app, cx);
        wait_for(&app, cx, |model| model.toast().is_some()).await;
        app.read_with(cx, |model, _| model.toast().map(|(kind, _)| kind))
    }

    #[gpui::test]
    async fn a_connection_that_is_not_there_is_reported_as_a_failure(cx: &mut TestAppContext) {
        let connect = |app: &Entity<AppModel>, cx: &mut TestAppContext| {
            cx.update(|cx| connect_to(app, "gone".into(), "Home Lab".into(), cx));
        };
        assert_eq!(sign_after(connect, cx).await, Some(ToastKind::Error));
    }

    #[gpui::test]
    async fn a_connection_that_stays_is_reported_as_a_failure(cx: &mut TestAppContext) {
        let mut open = Vec::new();
        let remove = |app: &Entity<AppModel>, cx: &mut TestAppContext| {
            let view = cx.new(|cx| RemoteView::new(app.clone(), cx));
            view.update(cx, |view, cx| {
                view.remove(LOCAL_CONNECTION_ID.into(), "This computer".into(), cx);
            });
            open.push(view);
        };
        assert_eq!(sign_after(remove, cx).await, Some(ToastKind::Error));
    }
}
