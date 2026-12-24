use gpui::Context;
use quiver_state::domain::QUIVER_DESKTOP_NAMESPACE;
use quiver_state::first_launch::{CardPointer, FirstLaunch, InstallFrom};

use super::{AppModel, History, Route};
use crate::services::AppServices;

pub(super) fn load(services: &AppServices) -> FirstLaunch {
    let store = services.key_value.as_ref();
    let first_launch = FirstLaunch::load(store, services.data_folder);
    if first_launch.is_over() {
        return first_launch;
    }
    if let Err(error) = FirstLaunch::save_begun(store) {
        log::warn!("the first launch is not shown again if it is left: {error}");
    }
    first_launch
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
        self.install_step = next.next_change_in().map(|wait| {
            cx.spawn(async move |app, cx| {
                cx.background_executor().timer(wait).await;
                let turned =
                    app.update(cx, |app, cx| app.turn_first_launch(next.after_change(), cx));
                if turned.is_err() {
                    log::debug!("Quiver closed during its first launch");
                }
            })
        });
        if next.is_over() {
            self.leave_first_launch();
        }
        cx.notify();
    }

    fn leave_first_launch(&mut self) {
        self.history = History::default();
        self.asked_dialog = None;
        if let Err(error) = FirstLaunch::save_seen(self.services.key_value.as_ref()) {
            log::error!("the first launch will be shown again: {error}");
        }
    }
}
