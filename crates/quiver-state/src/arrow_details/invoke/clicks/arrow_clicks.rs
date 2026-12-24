use futures_util::future::BoxFuture;

use super::click::{Answer, Click};
use super::{LaterClick, LaterClicks};
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::{StartAnswer, StartRequest};
use crate::extensions::RemovalAnswer;
use crate::Result;

#[derive(Default)]
pub(super) struct ArrowClicks {
    starts: Vec<Click<StartRequest, StartAnswer>>,
    removal: Option<Click<(), RemovalAnswer>>,
}

fn seen_by_others(action: &Action) -> LaterClick {
    match action {
        Action::Stop => LaterClick::End,
        _ => LaterClick::Another,
    }
}

impl ArrowClicks {
    pub(super) fn begin_or_join_start(
        &mut self,
        request: &StartRequest,
        begin: impl FnOnce(LaterClicks) -> BoxFuture<'static, Result<StartAnswer>>,
    ) -> Answer<StartAnswer> {
        self.starts.retain(Click::is_under_way);
        let others = self.starts.iter().filter(|click| click.request != *request);
        others.for_each(|click| click.later.note(seen_by_others(&request.action)));
        if let Some(answer) = self.starts.iter().find_map(|click| click.join(request)) {
            return answer;
        }
        let (click, answer) = Click::begin(request.clone(), begin);
        self.starts.extend(click);
        answer
    }

    pub(super) fn begin_or_join_removal(
        &mut self,
        begin: impl FnOnce() -> BoxFuture<'static, Result<RemovalAnswer>>,
    ) -> Answer<RemovalAnswer> {
        let starts = self.starts.iter();
        starts.for_each(|click| click.later.note(LaterClick::End));
        let last = self.removal.as_ref();
        if let Some(answer) = last.and_then(|click| click.join(&())) {
            return answer;
        }
        let (click, answer) = Click::begin((), |_| begin());
        self.removal = click;
        answer
    }
}

#[cfg(test)]
mod tests {
    use futures_util::future::FutureExt;

    use super::*;

    fn click(
        clicks: &mut ArrowClicks,
        action: Action,
        is_sent: bool,
    ) -> Answer<StartAnswer> {
        let request = StartRequest::new("local", "game@stable", action);
        clicks.begin_or_join_start(&request, |later| {
            let work = async move {
                if is_sent {
                    later.mark_sent();
                }
                later.give_up_after_another().await;
                Ok(StartAnswer::UpToDate)
            };
            work.boxed()
        })
    }

    #[test]
    fn a_run_goes_on_when_the_last_click_is_the_same_again() {
        let mut clicks = ArrowClicks::default();
        let first = click(&mut clicks, Action::Start, false);
        assert_eq!(first.clone().now_or_never(), None);
        drop(click(&mut clicks, Action::Stop, false));
        let third = click(&mut clicks, Action::Start, false);
        assert!(first.ptr_eq(&third));
        assert_eq!(first.now_or_never(), None);
    }

    #[test]
    fn a_run_that_gave_up_is_never_the_answer_to_a_new_click() {
        let mut clicks = ArrowClicks::default();
        let first = click(&mut clicks, Action::Start, false);
        let stop = click(&mut clicks, Action::Stop, false);
        let given_up = Some(Ok(StartAnswer::UpToDate));
        assert_eq!(first.clone().now_or_never(), given_up);
        let third = click(&mut clicks, Action::Start, false);
        assert!(!first.ptr_eq(&third));
        assert_eq!(third.now_or_never(), None);
        assert_eq!(stop.now_or_never(), given_up);
    }

    #[test]
    fn a_run_that_is_giving_up_is_not_joined_either() {
        let mut clicks = ArrowClicks::default();
        let request = StartRequest::new("local", "game@stable", Action::Start);
        let first = clicks.begin_or_join_start(&request, |later| {
            let work = async move {
                later.give_up_after_another().await;
                std::future::pending().await
            };
            work.boxed()
        });
        let _stop = click(&mut clicks, Action::Stop, false);
        assert_eq!(first.clone().now_or_never(), None);
        let third = click(&mut clicks, Action::Start, false);
        assert!(!first.ptr_eq(&third));
    }

    #[test]
    fn a_run_that_was_sent_before_a_stop_is_not_the_one_clicked_after_it() {
        let mut clicks = ArrowClicks::default();
        let first = click(&mut clicks, Action::Start, true);
        assert_eq!(first.clone().now_or_never(), None);
        assert!(first.ptr_eq(&click(&mut clicks, Action::Start, true)));
        let _stop = click(&mut clicks, Action::Stop, false);
        let third = click(&mut clicks, Action::Start, true);
        assert!(!first.ptr_eq(&third));
        assert_eq!(first.now_or_never(), None);
    }
}
