use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use futures_util::future::{BoxFuture, FutureExt};
use tokio::sync::watch;

use super::click::{Answer, Click};
use super::{StartAnswer, StartRequest};
use crate::Result;

type ArrowOfHost = (String, String);

#[derive(Clone, Default)]
pub(super) struct Clicks {
    last: Arc<Mutex<BTreeMap<ArrowOfHost, Click>>>,
}

impl Clicks {
    fn last(&self) -> MutexGuard<'_, BTreeMap<ArrowOfHost, Click>> {
        self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn answer_to(
        &self,
        request: &StartRequest,
        begin: impl FnOnce(watch::Receiver<()>) -> BoxFuture<'static, Result<StartAnswer>>,
    ) -> Answer {
        let arrow = (request.host.clone(), request.namespace.clone());
        let mut last = self.last();
        let under_way = last.get(&arrow).and_then(|click| click.answer_to(request));
        if let Some(answer) = under_way {
            return answer;
        }
        let (is_last, replaced) = watch::channel(());
        let answer = begin(replaced).shared();
        last.insert(arrow, Click::new(request, &answer, is_last));
        answer
    }

    pub(super) fn replace(
        &self,
        host: &str,
        namespace: &str,
    ) {
        self.last().remove(&(host.into(), namespace.into()));
    }
}
