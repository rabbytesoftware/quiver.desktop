use gpui::Context;
use quiver_state::arrow_app::CoreView;

use super::{AppModel, Route};

impl AppModel {
    pub fn shown_core(&self) -> (String, CoreView) {
        let services = &self.services;
        let core = CoreView::of(services.status.status(), &services.arrows);
        (services.host.id(), core)
    }

    pub fn open_own_window(
        &mut self,
        arrow: &str,
        cx: &mut Context<Self>,
    ) {
        let (host, core) = self.shown_core();
        match self.hosting.open_own_window(&host, &core, arrow) {
            true => cx.notify(),
            false => self.navigate(Route::arrow(arrow), cx),
        }
    }
}
