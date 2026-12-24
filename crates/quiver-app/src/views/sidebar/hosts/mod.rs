mod crossing;
mod host_button;
mod host_look;
mod panes;
mod rail;
mod switching;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod tests;
mod wheel;

use std::time::Instant;

use gpui::Task;
use quiver_state::sidebar::{HostSwipe, OverviewPull};

pub(super) use self::crossing::Crossing;
pub(super) use self::host_button::host_button;
pub(super) use self::panes::panes;
pub use self::rail::HostsRail;
pub(super) use self::wheel::wheel_listener;

pub(super) struct Hosts {
    pub crossing: Option<Crossing>,
    pub pulled: Option<f32>,
    pull: OverviewPull,
    swipe: HostSwipe,
    opened_at: Instant,
    wheel_rest: Option<Task<()>>,
    settling: Option<Task<()>>,
}

impl Hosts {
    pub(super) fn new(opened_at: Instant) -> Self {
        Self {
            crossing: None,
            pulled: None,
            pull: OverviewPull::default(),
            swipe: HostSwipe::default(),
            opened_at,
            wheel_rest: None,
            settling: None,
        }
    }
}
