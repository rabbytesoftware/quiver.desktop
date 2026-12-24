mod arrow_clicks;
mod click;
mod later_click;
mod later_clicks;
mod progress;
mod stage;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use futures_util::future::BoxFuture;

use self::arrow_clicks::ArrowClicks;
use self::click::Answer;
pub(super) use self::later_click::LaterClick;
pub(super) use self::later_clicks::LaterClicks;
use super::{StartAnswer, StartRequest};
use crate::extensions::RemovalAnswer;
use crate::Result;

type ArrowOfHost = (String, String);

#[derive(Clone, Default)]
pub(super) struct Clicks {
    arrows: Arc<Mutex<BTreeMap<ArrowOfHost, ArrowClicks>>>,
}

impl Clicks {
    fn arrows(&self) -> MutexGuard<'_, BTreeMap<ArrowOfHost, ArrowClicks>> {
        self.arrows.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn begin_or_join_start(
        &self,
        request: &StartRequest,
        begin: impl FnOnce(LaterClicks) -> BoxFuture<'static, Result<StartAnswer>>,
    ) -> Answer<StartAnswer> {
        self.arrows()
            .entry((request.host.clone(), request.namespace.clone()))
            .or_default()
            .begin_or_join_start(request, begin)
    }

    pub(super) fn begin_or_join_removal(
        &self,
        host: &str,
        namespace: &str,
        begin: impl FnOnce() -> BoxFuture<'static, Result<RemovalAnswer>>,
    ) -> Answer<RemovalAnswer> {
        self.arrows()
            .entry((host.into(), namespace.into()))
            .or_default()
            .begin_or_join_removal(begin)
    }
}
