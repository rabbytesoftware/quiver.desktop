mod arrow_clicks;
mod click;
mod later_click;
mod later_clicks;
mod progress;
mod stage;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use self::arrow_clicks::ArrowClicks;
use super::Tried;

pub(in crate::arrow_details) use self::later_click::LaterClick;
pub(in crate::arrow_details) use self::later_clicks::LaterClicks;

type ArrowOfHost = (String, String);

#[derive(Clone, Default)]
pub(super) struct Clicks {
    arrows: Arc<Mutex<BTreeMap<ArrowOfHost, ArrowClicks>>>,
}

impl Clicks {
    fn arrows(&self) -> MutexGuard<'_, BTreeMap<ArrowOfHost, ArrowClicks>> {
        self.arrows.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn begin(
        &self,
        host: &str,
        arrow: &str,
        tried: &Tried,
    ) -> Option<LaterClicks> {
        self.arrows()
            .entry((host.into(), arrow.into()))
            .or_default()
            .begin(tried)
    }

    pub(super) fn end(
        &self,
        host: &str,
        arrow: &str,
        later: &LaterClicks,
    ) {
        let on_host = (host.into(), arrow.into());
        if let Some(clicks) = self.arrows().get_mut(&on_host) {
            clicks.end(later);
        }
    }
}
