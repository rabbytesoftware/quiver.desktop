use gpui::App;
use quiver_state::arrow_details::banner::Action;
use quiver_state::arrow_details::invoke::StartRequest;
use quiver_state::namespace::with_selector;

use crate::views::arrow_page::ArrowPageView;
use crate::views::starting;

impl ArrowPageView {
    fn arrow_to_start(
        &self,
        action: &Action,
        cx: &App,
    ) -> Option<String> {
        let arrow = self.arrow.read(cx);
        let detail = arrow.detail()?;
        let follows_the_pick = matches!(action, Action::Install | Action::AddToLibrary);
        let picked = arrow
            .picked()
            .selector()
            .filter(|_| follows_the_pick && !detail.user_installed);
        Some(match picked {
            Some(selector) => with_selector(&detail.namespace, &selector),
            None => detail.namespace.clone(),
        })
    }

    pub(super) fn act(
        &self,
        action: Action,
        cx: &mut App,
    ) {
        let Some(namespace) = self.arrow_to_start(&action, cx) else {
            return;
        };
        let host = self.app.read(cx).services.host.id();
        let request = StartRequest::new(&host, &namespace, action);
        starting::start(&self.app, request, cx);
    }
}
