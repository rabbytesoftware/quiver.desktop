use futures_util::future::{BoxFuture, FutureExt, Shared, WeakShared};

use super::LaterClicks;
use crate::Result;

type Work<A> = BoxFuture<'static, Result<A>>;

pub(in crate::arrow_details::invoke) type Answer<A> = Shared<Work<A>>;

pub(super) struct Click<R, A> {
    pub(super) request: R,
    pub(super) later: LaterClicks,
    answer: WeakShared<Work<A>>,
}

impl<R: PartialEq, A: Clone> Click<R, A> {
    pub(super) fn begin(
        request: R,
        begin: impl FnOnce(LaterClicks) -> Work<A>,
    ) -> (Option<Self>, Answer<A>) {
        let later = LaterClicks::default();
        let answer = begin(later.clone()).shared();
        let click = answer.downgrade().map(|answer| Self {
            request,
            later,
            answer,
        });
        (click, answer)
    }

    pub(super) fn is_under_way(&self) -> bool {
        let answer = self.answer.upgrade();
        answer.is_some_and(|answer| answer.peek().is_none())
    }

    pub(super) fn join(
        &self,
        request: &R,
    ) -> Option<Answer<A>> {
        let answer = self.answer.upgrade()?;
        let is_same = self.request == *request && answer.peek().is_none();
        (is_same && self.later.joins_again()).then_some(answer)
    }
}
