use std::time::{Duration, Instant};

use gpui::{App, Context, ElementId, Window};

use crate::motion::repeated::Repeated;
use crate::spinners::spinner_clock::{aligned_now, wake};

pub(crate) struct SteppedTime(Instant);

impl SteppedTime {
    fn elapsed(
        &mut self,
        what: Repeated,
        cx: &mut Context<Self>,
    ) -> Duration {
        wake(what, cx.entity_id(), cx);
        aligned_now(cx).saturating_duration_since(self.0)
    }
}

pub(crate) fn stepped_time(
    what: Repeated,
    id: ElementId,
    window: &mut Window,
    cx: &mut App,
) -> Duration {
    let begun = window.use_keyed_state(id, cx, |_, cx| SteppedTime(aligned_now(cx)));
    begun.update(cx, |begun, cx| begun.elapsed(what, cx))
}
