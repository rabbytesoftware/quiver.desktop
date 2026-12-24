use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use quiver_platform::clock;
use quiver_state::downloads::Clock;

static NOT_KNOWN: Once = Once::new();

pub(super) fn system_clock() -> Clock {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = since.map_or(0, |since| since.as_millis());
    Clock {
        now_ms: i64::try_from(millis).unwrap_or(i64::MAX),
        has_24_hours: has_24_hours(),
        offset_ms: clock::offset_ms,
    }
}

fn has_24_hours() -> bool {
    clock::has_24_hours()
        .inspect_err(|error| NOT_KNOWN.call_once(|| log::warn!("{error}")))
        .unwrap_or_default()
}
