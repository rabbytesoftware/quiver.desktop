use futures_util::future::{BoxFuture, FutureExt};
use tokio::sync::watch;

use super::click::{Answer, Click};
use super::LaterClicks;
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::{StartAnswer, StartRequest};
use crate::extensions::RemovalAnswer;
use crate::Result;

#[derive(Default)]
pub(super) struct ArrowClicks {
    start: Option<Click<StartRequest, StartAnswer>>,
    removal: Option<Click<(), RemovalAnswer>>,
    any: watch::Sender<()>,
    end: watch::Sender<()>,
}

impl ArrowClicks {
    pub(super) fn begin_or_join_start(
        &mut self,
        request: &StartRequest,
        begin: impl FnOnce(LaterClicks) -> BoxFuture<'static, Result<StartAnswer>>,
    ) -> Answer<StartAnswer> {
        let last = self.start.as_ref();
        if let Some(answer) = last.and_then(|click| click.answer_under_way(request)) {
            return answer;
        }
        self.any.send_replace(());
        if request.action == Action::Stop {
            self.end.send_replace(());
        }
        let later = LaterClicks::new(self.any.subscribe(), self.end.subscribe());
        let answer = begin(later).shared();
        self.start = Some(Click::new(request.clone(), &answer));
        answer
    }

    pub(super) fn begin_or_join_removal(
        &mut self,
        begin: impl FnOnce() -> BoxFuture<'static, Result<RemovalAnswer>>,
    ) -> Answer<RemovalAnswer> {
        self.any.send_replace(());
        self.end.send_replace(());
        let last = self.removal.as_ref();
        if let Some(answer) = last.and_then(|click| click.answer_under_way(&())) {
            return answer;
        }
        let answer = begin().shared();
        self.removal = Some(Click::new((), &answer));
        answer
    }
}
