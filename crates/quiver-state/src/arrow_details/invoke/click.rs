use futures_util::future::{BoxFuture, Shared, WeakShared};
use tokio::sync::watch;

use super::{StartAnswer, StartRequest};
use crate::Result;

pub(super) type Answer = Shared<BoxFuture<'static, Result<StartAnswer>>>;

pub(super) struct Click {
    request: StartRequest,
    answer: Option<WeakShared<BoxFuture<'static, Result<StartAnswer>>>>,
    _is_last: watch::Sender<()>,
}

impl Click {
    pub(super) fn new(
        request: &StartRequest,
        answer: &Answer,
        is_last: watch::Sender<()>,
    ) -> Self {
        Self {
            request: request.clone(),
            answer: answer.downgrade(),
            _is_last: is_last,
        }
    }

    pub(super) fn answer_to(
        &self,
        request: &StartRequest,
    ) -> Option<Answer> {
        let answer = self.answer.as_ref()?.upgrade()?;
        let is_under_way = self.request == *request && answer.peek().is_none();
        is_under_way.then_some(answer)
    }
}
