mod asked_by;

use std::sync::Arc;

use gpui::{Context, Entity};
use quiver_state::connection::ConnectionState;
use quiver_state::domain::ConnectionStatus;
use quiver_state::remote::flows::connect;
use quiver_state::remote::{toast_for, ConnectionOutcome};
use quiver_state::sidebar::{HostAsk, HostCrossing, SwitchAnswer};
use quiver_ui::ToastKind;
use tokio::sync::oneshot;

use super::AppModel;
use crate::bridge::{follow_store, spawn_action};

pub(super) use self::asked_by::AskedBy;

pub(super) fn crossing_on(connections: &ConnectionState) -> HostCrossing {
    match connections.connections.is_empty() {
        true => HostCrossing::default(),
        false => HostCrossing::on(&connections.active_id),
    }
}

pub(super) fn follow_connections(
    model: &Entity<AppModel>,
    cx: &mut gpui::App,
) {
    model.update(cx, |model, cx| {
        let connections = model.services.connections.clone();
        follow_store(cx, connections.store(), AppModel::follow_active_host);
        model.keep_to_the_host_in_use(AskedBy::Quiver, cx);
    });
}

impl AppModel {
    pub fn go_to_host(
        &mut self,
        host: &str,
        cx: &mut Context<Self>,
    ) {
        self.cross_to(host, AskedBy::Person, cx);
    }

    pub(super) fn cross_to(
        &mut self,
        host: &str,
        by: AskedBy,
        cx: &mut Context<Self>,
    ) {
        let Some(name) = self.name_of_host(host) else {
            return log::debug!("{host} is no longer among the hosts");
        };
        let status = self.services.status.status();
        let asked = self.crossing.update(|hosts| hosts.chosen(host, status));
        if let Some(ask) = asked {
            self.connect_to(ask, name, by, cx);
        }
    }

    pub fn retry_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.services.status.status() != ConnectionStatus::Disconnected {
            return self.services.arrows.refresh_catalog();
        }
        let host = self.crossing.read(|hosts| hosts.shown().to_owned());
        self.go_to_host(&host, cx);
    }

    pub(super) fn report_connection(
        &mut self,
        outcome: &ConnectionOutcome,
        name: &str,
        by: AskedBy,
        cx: &mut Context<Self>,
    ) {
        if let Some(done) = toast_for(&self.translator, outcome, name) {
            return self.show_toast(ToastKind::Success, done, cx);
        }
        let problem = self.services.status.problem();
        let Some(refusal) = outcome.refusal(name, problem.as_ref(), &self.translator) else {
            return;
        };
        match by {
            AskedBy::Person => self.refuse(refusal, cx),
            AskedBy::Quiver => self.show_toast(ToastKind::Error, refusal.in_one_line(), cx),
        }
    }

    pub(super) fn name_of_host(
        &self,
        host: &str,
    ) -> Option<String> {
        self.services.connections.store().read(|state| {
            let mut hosts = state.connections.iter();
            let listed = hosts.find(|listed| listed.id == host)?;
            Some(listed.name.clone())
        })
    }

    fn connect_to(
        &mut self,
        ask: HostAsk,
        name: String,
        by: AskedBy,
        cx: &mut Context<Self>,
    ) {
        let services = Arc::clone(&self.services);
        let to = ask.host.clone();
        let (tell, is_asked) = oneshot::channel::<()>();
        let before = self.host_asked.replace(is_asked);
        let work = async move {
            if let Some(before) = before {
                let asked = before.await;
                asked.unwrap_or_else(|_| log::debug!("the host before was never asked for"));
            }
            let (backend, connections) = (services.backend.as_ref(), &services.connections);
            let connecting = connect(backend, connections, &to, || services.status.status());
            let telling = async move {
                if tell.send(()).is_err() {
                    log::debug!("no other host was chosen after this one");
                }
            };
            tokio::join!(biased; connecting, telling).0
        };
        let handle = self.handle().clone();
        spawn_action(cx, &handle, work, move |model: &mut Self, outcome, cx| {
            model.connected(&ask, &name, by, &outcome, cx);
        });
    }

    fn connected(
        &mut self,
        ask: &HostAsk,
        name: &str,
        by: AskedBy,
        outcome: &ConnectionOutcome,
        cx: &mut Context<Self>,
    ) {
        let answer = self.crossing.update(|hosts| hosts.answered(ask, outcome));
        if answer == SwitchAnswer::Awaited {
            self.report_connection(outcome, name, by, cx);
        }
        self.follow_active_host(cx);
    }

    fn follow_active_host(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if self.moves_to_the_active_host() {
            self.keep_to_the_host_in_use(AskedBy::Quiver, cx);
        }
    }

    fn moves_to_the_active_host(&self) -> bool {
        let connections = self.services.connections.snapshot();
        if connections.connections.is_empty() {
            return false;
        }
        let before = self.crossing.snapshot();
        let mut after = before.clone();
        after.moved_to(&connections.active_id);
        let has_moved = after != before;
        if has_moved {
            self.crossing.set(after);
        }
        has_moved
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use quiver_state::connection::FakeBackend;
    use quiver_state::refused::RefusedPress;
    use quiver_state::sidebar::CrossingStage;
    use quiver_state::Error;
    use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};
    use tokio::sync::Mutex;

    use super::*;
    use crate::views::remote::testing::{app_with_lab, until, LAB, NAS};

    const HERE: &str = "local";

    type Answers = UnboundedSender<Result<(), Error>>;

    fn answered_by_hand(backend: &FakeBackend) -> [Answers; 3] {
        let (tell, _) = unbounded_channel();
        told_and_answered_by_hand(backend, tell)
    }

    fn told_and_answered_by_hand(
        backend: &FakeBackend,
        tell: UnboundedSender<String>,
    ) -> [Answers; 3] {
        let (senders, waiting): (Vec<_>, Vec<_>) = (0..3).map(|_| unbounded_channel()).unzip();
        let waiting: Vec<_> = waiting
            .into_iter()
            .map(|answers| Arc::new(Mutex::new(answers)))
            .collect();
        backend.answer_switches_with(move |host| {
            let place = [HERE, LAB, NAS].iter().position(|known| *known == host);
            let answers = waiting[place.unwrap()].clone();
            tell.send(host).ok();
            async move { answers.lock().await.recv().await.unwrap() }
        });
        senders.try_into().unwrap()
    }

    fn go(
        app: &Entity<AppModel>,
        host: &str,
        cx: &mut TestAppContext,
    ) {
        app.update(cx, |app, cx| app.go_to_host(host, cx));
    }

    fn told(
        app: &Entity<AppModel>,
        cx: &TestAppContext,
    ) -> (String, Option<String>) {
        app.read_with(cx, |app, _| {
            let toast = app.toast().map(|(_, message)| message.to_string());
            (app.crossing.read(|hosts| hosts.shown().to_owned()), toast)
        })
    }

    async fn is_settled(
        app: &Entity<AppModel>,
        cx: &TestAppContext,
    ) {
        until(app, cx, |crossing| !crossing.is_under_way()).await;
        app.read_with(cx, |app, _| app.crossing.update(HostCrossing::slid));
    }

    #[gpui::test]
    async fn back_while_the_switch_runs_goes_back_and_says_nothing(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        let [here, lab, _] = answered_by_hand(&backend);
        go(&app, LAB, cx);
        go(&app, HERE, cx);
        let shown = app.read_with(cx, |app, _| app.crossing.snapshot());
        assert_eq!(shown.shown(), HERE);
        let stage = shown.slide().map(|slide| slide.stage);
        assert_eq!(stage, Some(CrossingStage::Returning));
        lab.send(Err(Error::Superseded)).unwrap();
        here.send(Ok(())).unwrap();
        is_settled(&app, cx).await;
        assert_eq!(told(&app, cx), (HERE.into(), None));
    }

    #[gpui::test]
    async fn an_answer_to_the_first_press_that_comes_last_undoes_nothing(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        let (tell, mut asked) = unbounded_channel();
        backend.answer_switches_with(move |_| {
            let (answer, waits) = oneshot::channel();
            tell.send(answer).unwrap();
            async move { waits.await.unwrap() }
        });
        let mut presses = Vec::new();
        for host in [LAB, HERE, LAB] {
            go(&app, host, cx);
            presses.push(asked.recv().await.unwrap());
        }
        let last = presses.pop().unwrap();
        let mut changes = app.read_with(cx, |app, _| app.crossing.subscribe());
        for older in presses.into_iter().rev() {
            older.send(Err(Error::Superseded)).unwrap();
            changes.changed().await.unwrap();
            let shown = app.read_with(cx, |app, _| app.crossing.snapshot());
            assert_eq!((shown.shown(), shown.is_under_way()), (LAB, true));
        }
        last.send(Ok(())).unwrap();
        is_settled(&app, cx).await;
        assert_eq!(told(&app, cx), (LAB.into(), None));
    }

    #[gpui::test]
    async fn the_last_host_that_was_chosen_wins(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        let (tell, mut asked) = unbounded_channel();
        let [_, lab, nas] = told_and_answered_by_hand(&backend, tell);
        for host in [LAB, NAS, NAS] {
            go(&app, host, cx);
        }
        let mut hosts = [asked.recv().await, asked.recv().await];
        hosts.sort();
        assert_eq!(hosts, [Some(LAB.to_owned()), Some(NAS.to_owned())]);
        let mut changes = app.read_with(cx, |app, _| app.crossing.subscribe());
        lab.send(Err(Error::Certificate { host: LAB.into() }))
            .unwrap();
        changes.changed().await.unwrap();
        let shown = app.read_with(cx, |app, _| app.crossing.snapshot());
        assert_eq!((shown.shown(), shown.is_under_way()), (NAS, true));
        nas.send(Ok(())).unwrap();
        is_settled(&app, cx).await;
        assert_eq!(told(&app, cx), (NAS.into(), None));
        let asked = [LAB, NAS].map(|host| format!("switch_connection {host}"));
        assert_eq!(backend.calls(), asked);
    }

    #[gpui::test]
    async fn a_host_that_does_not_answer_is_still_the_one_in_use(cx: &mut TestAppContext) {
        let (app, _) = app_with_lab(cx).await;
        app.read_with(cx, |app, _| {
            app.services
                .status
                .set_status(ConnectionStatus::Disconnected);
        });
        go(&app, LAB, cx);
        is_settled(&app, cx).await;
        let said = Some("Couldn't reach Home Lab. Can't reach quiver.core.".to_owned());
        assert_eq!(told(&app, cx), (LAB.into(), said));
    }

    #[gpui::test]
    async fn a_switch_that_is_refused_goes_back(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        for (answer, said) in [
            (Error::HostRemoved, None),
            (
                Error::Certificate { host: LAB.into() },
                Some("Couldn't switch to Home Lab. The certificate of lab isn't valid.".to_owned()),
            ),
        ] {
            let [_, lab, _] = answered_by_hand(&backend);
            go(&app, LAB, cx);
            lab.send(Err(answer)).unwrap();
            is_settled(&app, cx).await;
            assert_eq!(told(&app, cx), (HERE.into(), said));
        }
    }

    #[gpui::test]
    async fn a_lost_host_is_asked_again_where_it_is(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        app.update(cx, |app, cx| app.retry_host(cx));
        assert_eq!(backend.call_count("switch_connection local"), 0);
        app.update(cx, |app, cx| {
            app.services
                .status
                .set_status(ConnectionStatus::Disconnected);
            app.retry_host(cx);
            assert!(app.crossing.read(HostCrossing::is_under_way));
        });
        is_settled(&app, cx).await;
        assert_eq!(backend.call_count("switch_connection local"), 1);
        let (shown, said) = told(&app, cx);
        assert_eq!(shown, HERE);
        assert!(said.is_some_and(|said| said.starts_with("Couldn't reach")));
    }

    #[gpui::test]
    async fn a_host_that_became_active_elsewhere_is_followed(cx: &mut TestAppContext) {
        let (app, backend) = app_with_lab(cx).await;
        go(&app, "gone", cx);
        assert_eq!(backend.calls(), Vec::<String>::new());
        app.read_with(cx, |app, _| {
            let connections = &app.services.connections;
            connections.set_from_event(connections.snapshot().connections, LAB);
        });
        until(&app, cx, |crossing| crossing.shown() == LAB).await;
        is_settled(&app, cx).await;
        assert_eq!(told(&app, cx), (LAB.into(), None));
    }

    #[gpui::test]
    async fn only_a_host_that_quiver_goes_to_by_itself_is_told_in_a_passing_toast(
        cx: &mut TestAppContext
    ) {
        let (app, _) = app_with_lab(cx).await;
        let lost = ConnectionOutcome::ConnectFailed(Error::Unreachable("down".into()));
        let (added, reason) = (ConnectionOutcome::Added, "Can't reach quiver.core.");
        let title = "Couldn't switch to Home Lab";
        let press = RefusedPress::saying(title.into(), reason.into());
        app.update(cx, |model, cx| {
            model.refusals_are_told_in_a_window();
            for (outcome, by, toast, refusal) in [
                (
                    &added,
                    AskedBy::Person,
                    Some((ToastKind::Success, "Added Home Lab".to_owned())),
                    None,
                ),
                (
                    &lost,
                    AskedBy::Quiver,
                    Some((ToastKind::Error, format!("{title}. {reason}"))),
                    None,
                ),
                (&lost, AskedBy::Person, None, Some(press)),
            ] {
                model.passing_toast = None;
                model.report_connection(outcome, "Home Lab", by, cx);
                let toast = toast.map(|(kind, line)| (kind, line.into()));
                assert_eq!(model.toast(), toast, "{outcome:?} {by:?}");
                assert_eq!(model.begin_the_next_refusal(), refusal);
            }
        });
    }
}
