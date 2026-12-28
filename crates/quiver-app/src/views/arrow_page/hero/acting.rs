use gpui::{App, Context};
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::arrow_details::version::arrow_to_start;
use quiver_state::first_launch::InstallFrom;

use crate::model::AppModel;
use crate::views::arrow_page::ArrowPageView;
use crate::views::starting;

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
        let model = self.app.read(cx);
        let request = StartRequest::new(&model.services.host.id(), &acts_on, action)
            .shown_on(&detail.namespace)
            .named(&detail.name);
        starting::start(&self.app, request, cx);
    }
}
