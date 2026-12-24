use gpui::App;
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::{PlatformCheck, StartRequest};
use quiver_state::arrow_details::version::arrow_to_start;

use crate::views::arrow_page::ArrowPageView;
use crate::views::starting;

impl ArrowPageView {
    pub(super) fn act(
        &self,
        action: Action,
        cx: &mut App,
    ) {
        let arrow = self.arrow.read(cx);
        let Some(detail) = arrow.detail() else {
            return;
        };
        let namespace = arrow_to_start(detail, arrow.picked(), &action);
        let host = self.app.read(cx).services.host.id();
        let request = StartRequest::new(&host, &namespace, action);
        starting::start(&self.app, request, cx);
    }

    pub(super) fn act_anyway(
        &self,
        action: Action,
        cx: &mut App,
    ) {
        let Some(detail) = self.arrow.read(cx).detail() else {
            return;
        };
        let host = self.app.read(cx).services.host.id();
        let request = StartRequest {
            platform_check: PlatformCheck::Accepted,
            ..StartRequest::new(&host, &detail.namespace, action)
        };
        starting::start(&self.app, request, cx);
    }
}
