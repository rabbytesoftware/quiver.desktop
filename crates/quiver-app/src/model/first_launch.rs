use std::time::Duration;

use gpui::{Context, Task};
use quiver_state::domain::QUIVER_DESKTOP_NAMESPACE;
use quiver_state::first_launch::{CardPointer, FirstLaunch, InstallFrom};
use quiver_state::settings::SettingsTab;

use super::{AppModel, History, Route};
use crate::services::AppServices;

pub(super) fn save_begun(services: &AppServices) {
    if let Err(error) = FirstLaunch::save_begun(services.key_value.as_ref()) {
        log::warn!("the first launch is not shown again if it is left: {error}");
    }
}

impl AppModel {
    pub fn begin_first_launch(&mut self) {
        self.first_launch = FirstLaunch::Waiting;
        self.history = History::from(Route::FirstLaunch);
    }

    pub(super) fn is_open_to(
        &self,
        route: &Route,
    ) -> bool {
        let is_quiver = route.arrow_namespace() == Some(QUIVER_DESKTOP_NAMESPACE);
        self.first_launch.is_over() || is_quiver || *route == Route::FirstLaunch
    }

    pub fn point_at_card(
        &mut self,
        pointer: CardPointer,
        cx: &mut Context<Self>,
    ) {
        if self.card_pointer != pointer {
            self.card_pointer = pointer;
            cx.notify();
        }
    }

    pub fn install_quiver(
        &mut self,
        from: InstallFrom,
        cx: &mut Context<Self>,
    ) {
        let next = self.first_launch.after_install(from);
        if next != self.first_launch {
            self.turn_first_launch(next, cx);
        }
    }

    fn turn_first_launch(
        &mut self,
        next: FirstLaunch,
        cx: &mut Context<Self>,
    ) {
        self.first_launch = next;
        self.install_step = next
            .next_change_in()
            .map(|wait| Self::next_step_after(wait, next.after_change(), cx));
        if next.is_over() {
            self.leave_first_launch();
        }
        cx.notify();
    }

    fn next_step_after(
        wait: Duration,
        next: FirstLaunch,
        cx: &Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |app, cx| {
            cx.background_executor().timer(wait).await;
            let turned = app.update(cx, |app, cx| app.turn_first_launch(next, cx));
            if turned.is_err() {
                log::debug!("Quiver closed during its first launch");
            }
        })
    }

    pub fn check_the_engine(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        if !self.first_launch.is_over() {
            self.put_off_first_launch();
        }
        let tab = SettingsTab::Engine;
        self.navigate(Route::Settings { tab }, cx);
    }

    fn put_off_first_launch(&mut self) {
        self.first_launch = FirstLaunch::Over;
        self.install_step = None;
        self.history = History::default();
        self.asked_dialog = None;
    }

    fn leave_first_launch(&mut self) {
        self.history = History::default();
        self.asked_dialog = None;
        if let Err(error) = FirstLaunch::save_seen(self.services.key_value.as_ref()) {
            log::error!("the first launch will be shown again: {error}");
        }
    }
}
