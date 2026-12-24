use futures_util::future::{BoxFuture, Shared, WeakShared};

use crate::Result;

type Work<A> = BoxFuture<'static, Result<A>>;

pub(in crate::arrow_details::invoke) type Answer<A> = Shared<Work<A>>;

pub(super) struct Click<R, A> {
    request: R,
    answer: Option<WeakShared<Work<A>>>,
}

impl<R: PartialEq, A: Clone> Click<R, A> {
    pub(super) fn new(
        request: R,
        answer: &Answer<A>,
    ) -> Self {
        Self {
            request,
            answer: answer.downgrade(),
        }
    }

    pub(super) fn answer_under_way(
        &self,
        request: &R,
    ) -> Option<Answer<A>> {
        let answer = self.answer.as_ref()?.upgrade()?;
        let is_under_way = self.request == *request && answer.peek().is_none();
        is_under_way.then_some(answer)
    }
}
