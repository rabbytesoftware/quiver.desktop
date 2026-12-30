mod crossing;
mod host_button;
mod host_look;
mod panes;
mod rail;
mod tab_handles;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod wheel;

use std::time::Instant;

use gpui::{App, Context, FocusHandle, Task, Window};
use quiver_state::sidebar::{CrossingSlide, HostSwipe, OverviewPull};

pub(super) use self::host_button::host_button;
pub(in crate::views) use self::host_look::icon_of;
pub(super) use self::panes::panes;
pub use self::rail::HostsRail;
pub(super) use self::wheel::wheel_listener;

use self::host_button::hosts_of;
use self::tab_handles::TabHandles;
use super::library::Library;
use super::Sidebar;
use crate::model::AppModel;

pub(super) struct Hosts {
    slide: Option<CrossingSlide>,
    beside: Option<Library>,
    pub has_moved: bool,
    pub pulled: Option<f32>,
    pull: OverviewPull,
    swipe: HostSwipe,
    opened_at: Instant,
    wheel_rest: Option<Task<()>>,
    sliding: Option<Task<()>>,
    button: FocusHandle,
    tabs: TabHandles,
}

impl Hosts {
    pub(super) fn new(cx: &Context<Sidebar>) -> Self {
        Self {
            slide: None,
            beside: None,
            has_moved: false,
            pulled: None,
            pull: OverviewPull::default(),
            swipe: HostSwipe::default(),
            opened_at: cx.background_executor().now(),
            wheel_rest: None,
            sliding: None,
            button: cx.focus_handle().tab_stop(true),
            tabs: TabHandles::default(),
        }
    }

    pub(super) fn follow_tabs(
        &mut self,
        app: &AppModel,
        cx: &App,
    ) {
        self.tabs.follow(&hosts_of(app), cx);
    }

    pub(super) fn is_reached_by_key(
        &self,
        window: &Window,
    ) -> bool {
        self.tabs.have_the_keyboard(window)
    }

    pub(super) fn has_keyboard(
        &self,
        window: &Window,
    ) -> bool {
        self.button.is_focused(window) || self.tabs.have_the_keyboard(window)
    }
}
