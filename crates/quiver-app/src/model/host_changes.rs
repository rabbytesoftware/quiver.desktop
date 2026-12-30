use std::future::Future;

use gpui::{App, Context};
use quiver_state::domain::LOCAL_CONNECTION_ID;
use quiver_state::remote::flows::{add, remove, rename};
use quiver_state::remote::{AddSubmission, ConnectionOutcome};
use quiver_state::settings::preferences::save_remote_control;
use quiver_state::settings::RemoteControl;
use quiver_state::sidebar::OverviewEvent;

use super::hosts::AskedBy;
use super::AppModel;
use crate::bridge::spawn_action;

impl AppModel {
    pub fn turn_remote_control(
        &mut self,
        remote_control: RemoteControl,
        cx: &mut Context<Self>,
    ) {
        self.remote_control = remote_control;
        save_remote_control(self.services.key_value.as_ref(), remote_control);
        if !remote_control.is_on() {
            self.turn_overview(OverviewEvent::RemoteTurnedOff, cx);
            self.keep_to_the_host_in_use(AskedBy::Person, cx);
        }
        cx.notify();
    }

    pub(super) fn keep_to_the_host_in_use(
        &mut self,
        by: AskedBy,
        cx: &mut Context<Self>,
    ) {
        let shown = self.crossing.read(|hosts| hosts.shown().to_owned());
        let wanted = self.remote_control.host_in_use(&shown);
        if wanted != shown {
            self.cross_to(wanted, by, cx);
        }
    }

    pub fn add_host(
        &mut self,
        submission: AddSubmission,
        on_end: impl FnOnce(&ConnectionOutcome, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        let backend = self.services.backend.clone();
        let name = submission.name.clone();
        let work = async move { add(backend.as_ref(), &submission).await };
        self.change_hosts(name, work, on_end, cx);
    }

    pub fn rename_host(
        &mut self,
        host: String,
        name: String,
        on_end: impl FnOnce(&ConnectionOutcome, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        let backend = self.services.backend.clone();
        let new_name = name.clone();
        let work = async move { rename(backend.as_ref(), &host, &new_name).await };
        self.change_hosts(name, work, on_end, cx);
    }

    pub fn remove_host(
        &mut self,
        host: String,
        cx: &mut Context<Self>,
    ) {
        let Some(name) = self.name_of_host(&host) else {
            return log::debug!("{host} is no longer among the hosts");
        };
        let (backend, saved) = (self.services.backend.clone(), self.services.saved.clone());
        let (removed, app) = (host.clone(), cx.weak_entity());
        let work = async move { remove(backend.as_ref(), &saved, &host).await };
        let on_end = move |outcome: &ConnectionOutcome, cx: &mut App| {
            if *outcome == ConnectionOutcome::Removed {
                app.update(cx, |app, cx| app.leave(&removed, cx)).ok();
            }
        };
        self.change_hosts(name, work, on_end, cx);
    }

    fn leave(
        &mut self,
        host: &str,
        cx: &mut Context<Self>,
    ) {
        if self.crossing.read(|hosts| hosts.shown() == host) {
            self.go_to_host(LOCAL_CONNECTION_ID, cx);
        }
    }

    fn change_hosts(
        &self,
        name: String,
        work: impl Future<Output = ConnectionOutcome> + Send + 'static,
        on_end: impl FnOnce(&ConnectionOutcome, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        let handle = self.handle().clone();
        spawn_action(cx, &handle, work, move |model: &mut Self, outcome, cx| {
            model.report_connection(&outcome, &name, AskedBy::Person, cx);
            cx.defer(move |cx| on_end(&outcome, cx));
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{Entity, TestAppContext};
    use quiver_state::settings::preferences::load_remote_control;
    use quiver_state::sidebar::{HostCrossing, Overview};
    use tokio::sync::mpsc::unbounded_channel;

    use super::*;
    use crate::views::refused::testing::Refusals;
    use crate::views::remote::testing::{app_with_lab, arrived, until, LAB, NAS};
    use crate::views::starting::testing::wait_for;

    const TOAST_IS_GONE: Duration = Duration::from_secs(3);

    fn is_kept(app: &AppModel) -> RemoteControl {
        load_remote_control(app.services.key_value.as_ref())
    }

    async fn is_here(
        app: &Entity<AppModel>,
        cx: &TestAppContext,
    ) {
        let is_here = |crossing: &HostCrossing| {
            crossing.shown() == LOCAL_CONNECTION_ID && !crossing.is_under_way()
        };
        until(app, cx, is_here).await;
    }

    #[gpui::test]
    async fn without_remote_control_quiver_uses_this_computer(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        app.update(cx, |app, cx| {
            app.turn_remote_control(RemoteControl::On, cx);
            assert_eq!(is_kept(app), RemoteControl::On);
            app.go_to_host(LAB, cx);
        });
        arrived(&app, cx).await;
        app.update(cx, |app, cx| {
            app.turn_overview(OverviewEvent::HostButton, cx);
            app.turn_remote_control(RemoteControl::Off, cx);
            assert_eq!(
                (app.overview, is_kept(app)),
                (Overview::Closed, RemoteControl::Off)
            );
        });
        is_here(&app, cx).await;
        assert_eq!(backend.call_count("switch_connection local"), 1);
    }

    #[gpui::test]
    async fn a_host_from_before_is_left_while_remote_control_is_off(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        let (tell, mut asked) = unbounded_channel();
        backend.answer_switches_with(move |host| {
            tell.send(host).unwrap();
            async { Ok(()) }
        });
        app.update(cx, |app, _| app.remote_control = RemoteControl::Off);
        app.read_with(cx, |app, _| {
            let hosts = &app.services.connections;
            hosts.set_from_event(hosts.snapshot().connections, LAB);
        });
        assert_eq!(asked.recv().await.as_deref(), Some(LOCAL_CONNECTION_ID));
        is_here(&app, cx).await;
    }

    #[gpui::test]
    async fn quiver_leaves_the_host_in_use_when_it_is_removed_and_no_other(
        cx: &mut TestAppContext
    ) {
        let (app, backend) = app_with_lab(cx).await;
        app.update(cx, |app, cx| app.go_to_host(LAB, cx));
        arrived(&app, cx).await;
        for (removed, switches) in [(NAS, 0), (LAB, 1)] {
            cx.executor().advance_clock(TOAST_IS_GONE);
            cx.run_until_parked();
            app.update(cx, |app, cx| app.remove_host(removed.into(), cx));
            wait_for(&app, cx, |app| app.toast().is_some()).await;
            cx.run_until_parked();
            let to_here = "switch_connection local";
            if switches > 0 {
                is_here(&app, cx).await;
            }
            assert_eq!(backend.call_count(to_here), switches, "{removed}");
        }
    }

    #[gpui::test]
    async fn a_change_of_the_hosts_that_is_refused_is_told(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        let mut refusals = Refusals::of(&app, cx);
        app.update(refusals.window, |app, cx| {
            app.remove_host(LOCAL_CONNECTION_ID.into(), cx);
        });
        let title = "Couldn't remove Local";
        refusals
            .is_told_alone(title, "The local connection stays.")
            .await;
        backend.refuse_the_certificate_of("cellar");
        let submission = AddSubmission {
            name: "Cellar".into(),
            url: "https://cellar".into(),
            code: "123456".into(),
        };
        app.update(refusals.window, |app, cx| {
            app.add_host(submission, |_, _| {}, cx);
        });
        let reason = "The certificate of cellar isn't valid.";
        refusals.is_told_alone("Couldn't add Cellar", reason).await;
    }
}
