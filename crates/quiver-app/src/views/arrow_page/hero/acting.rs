use gpui::{App, Context};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::version::arrow_to_start;
use quiver_state::first_launch::InstallFrom;

use crate::model::AppModel;
use crate::views::arrow_page::ArrowPageView;
use crate::views::starting::{self, AskedFrom};

impl ArrowPageView {
    pub(super) fn act(
        &self,
        action: Action,
        cx: &mut App,
    ) {
        if !self.app.read(cx).first_launch.is_over() {
            let install = |app: &mut AppModel, cx: &mut Context<AppModel>| {
                app.install_quiver(InstallFrom::Page, cx);
            };
            return self.app.update(cx, install);
        }
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let acts_on = arrow_to_start(detail, arrow.picked(), &action);
        let request = StartRequest::new(&self.host(cx), &acts_on, action);
        self.send(request, cx);
    }

    pub(super) fn act_anyway(
        &self,
        action: Action,
        acts_on: &str,
        cx: &mut App,
    ) {
        let request = StartRequest::new(&self.host(cx), acts_on, action);
        self.send(request.on_any_platform(), cx);
    }

    fn host(
        &self,
        cx: &App,
    ) -> String {
        self.app.read(cx).services.host.id()
    }

    fn send(
        &self,
        request: StartRequest,
        cx: &mut App,
    ) {
        let Some(detail) = self.arrow.read(cx).detail() else {
            return;
        };
        let request = request.shown_on(&detail.namespace);
        let from = AskedFrom::page_of_the_arrow(self.app.read(cx));
        starting::start_from(&self.app, request, from, cx);
    }
}
