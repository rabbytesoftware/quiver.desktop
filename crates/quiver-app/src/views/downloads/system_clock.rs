use std::time::{SystemTime, UNIX_EPOCH};

use quiver_platform::clock;
use quiver_state::downloads::Clock;

pub(super) fn system_clock() -> Clock {
    now(Clock {
        now_ms: 0,
        has_24_hours: clock::has_24_hours(),
        offset_ms: clock::offset_ms,
    })
}

pub(super) fn now(clock: Clock) -> Clock {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    let millis = since.map_or(0, |since| since.as_millis());
    Clock {
        now_ms: i64::try_from(millis).unwrap_or(i64::MAX),
        ..clock
    }
}
