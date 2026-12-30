use std::collections::HashMap;

use gpui::{App, FocusHandle, Window};
use quiver_state::sidebar::HostTab;

#[derive(Default)]
pub(super) struct TabHandles(HashMap<String, FocusHandle>);

impl TabHandles {
    pub(super) fn follow(
        &mut self,
        hosts: &[HostTab],
        cx: &App,
    ) {
        self.0
            .retain(|id, _| hosts.iter().any(|host| host.id == *id));
        for host in hosts {
            let handle = || cx.focus_handle().tab_stop(true);
            self.0.entry(host.id.clone()).or_insert_with(handle);
        }
    }

    pub(super) fn of(
        &self,
        host: &str,
    ) -> Option<&FocusHandle> {
        self.0.get(host)
    }

    pub(super) fn have_the_keyboard(
        &self,
        window: &Window,
    ) -> bool {
        self.0.values().any(|tab| tab.is_focused(window))
    }
}
