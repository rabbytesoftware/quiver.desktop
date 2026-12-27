use std::time::{Duration, Instant};

use gpui::{App, Global};

use crate::spinners::spinner_clock::aligned_now;

#[derive(Debug, Clone, Copy)]
pub(super) struct SheenClock(Instant);

impl Global for SheenClock {}

impl SheenClock {
    pub(super) fn elapsed(cx: &mut App) -> Duration {
        let now = aligned_now(cx);
        if let Some(Self(begun)) = cx.try_global::<Self>() {
            return now.saturating_duration_since(*begun);
        }
        cx.set_global(Self(now));
        Duration::ZERO
    }
}
