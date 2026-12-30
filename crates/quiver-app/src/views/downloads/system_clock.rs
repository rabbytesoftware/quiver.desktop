use std::sync::Once;

use quiver_platform::clock;
use quiver_state::downloads::Clock;

use crate::services::system_time;

static NOT_KNOWN: Once = Once::new();

pub(super) fn system_clock() -> Clock {
    Clock {
        now_ms: system_time(),
        has_24_hours: has_24_hours(),
        offset_ms: clock::offset_ms,
    }
}

fn has_24_hours() -> bool {
    clock::has_24_hours()
        .inspect_err(|error| NOT_KNOWN.call_once(|| log::warn!("{error}")))
        .unwrap_or_default()
}
