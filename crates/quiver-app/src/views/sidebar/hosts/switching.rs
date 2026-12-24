use gpui::Context;
use quiver_state::remote::flows::connect;
use quiver_state::remote::{toast_for, ConnectionOutcome};
use quiver_ui::{HostPanes, SlideStage, ToastKind};

use super::crossing::{towards, Crossing};
use crate::bridge::spawn_action;
use crate::views::sidebar::library::Library;
use crate::views::sidebar::Sidebar;

impl Sidebar {
    pub(super) fn host_ids(
        &self,
        cx: &Context<Self>,
    ) -> Vec<String> {
        let connections = self.app.read(cx).services.connections.snapshot();
        let hosts = connections.connections.into_iter();
        hosts.map(|host| host.id).collect()
    }

    pub(super) fn is_crossing(&self) -> bool {
        self.hosts
            .crossing
            .as_ref()
            .is_some_and(Crossing::is_running)
    }

    pub(super) fn go_to_host(
        &mut self,
        host: &str,
        cx: &mut Context<Self>,
    ) {
        if self.is_crossing() || self.library.host() == host {
            return;
        }
        let hosts = self.host_ids(cx);
        let place = |id: &str| hosts.iter().position(|listed| listed == id);
        let Some(to) = place(host) else {
            return;
        };
        let from = place(self.library.host()).unwrap_or(to);
        self.hosts.crossing = Some(Crossing::going(host.to_owned(), towards(from, to)));
        self.settle(cx);
        self.switch_to(host, cx);
    }

    pub(super) fn switch_to(
        &mut self,
        host: &str,
        cx: &mut Context<Self>,
    ) {
        let app = self.app.read(cx);
        let services = app.services.clone();
        let (handle, id) = (app.handle().clone(), host.to_owned());
        let named = services.connections.snapshot().connections;
        let name = named.into_iter().find(|listed| listed.id == id);
        let name = name.map_or_else(|| id.clone(), |listed| listed.name);
        let work = async move {
            let status = || services.status.status();
            connect(
                services.backend.as_ref(),
                &services.connections,
                &id,
                status,
            )
            .await
        };
        spawn_action(cx, &handle, work, move |sidebar: &mut Self, outcome, cx| {
            sidebar.switched(outcome, &name, cx);
        });
    }

    fn switched(
        &mut self,
        outcome: ConnectionOutcome,
        name: &str,
        cx: &mut Context<Self>,
    ) {
        if matches!(outcome, ConnectionOutcome::Connected { .. }) {
            return;
        }
        self.app.update(cx, |app, cx| {
            let message = toast_for(&app.translator, &outcome, name);
            app.show_toast(ToastKind::Error, message, cx);
        });
        if let Some(crossing) = &mut self.hosts.crossing {
            crossing.stage = SlideStage::Returning;
        }
        self.settle(cx);
    }

    pub(super) fn settle(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let timer = cx.background_executor().timer(HostPanes::SLIDE);
        self.hosts.settling = Some(cx.spawn(async move |sidebar, cx| {
            timer.await;
            sidebar.update(cx, Self::settled).ok();
        }));
        cx.notify();
    }

    fn settled(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        match &mut self.hosts.crossing {
            Some(crossing) if crossing.is_waiting() => crossing.is_over = true,
            crossing => *crossing = None,
        }
        self.read_library(cx);
    }

    pub(in crate::views::sidebar) fn arrive(
        &mut self,
        left: Library,
        cx: &mut Context<Self>,
    ) {
        let host = self.library.host();
        let expected = self.hosts.crossing.take().filter(|going| going.to == host);
        if let Some(mut crossing) = expected {
            if !crossing.is_over {
                crossing.left = Some(left);
                self.hosts.crossing = Some(crossing);
            }
            return;
        }
        let hosts = self.host_ids(cx);
        let place = |id: &str| hosts.iter().position(|listed| listed == id);
        let Some((from, to)) = place(left.host()).zip(place(host)) else {
            return;
        };
        let mut crossing = Crossing::going(host.to_owned(), towards(from, to));
        crossing.left = Some(left);
        self.hosts.crossing = Some(crossing);
        self.settle(cx);
    }
}
