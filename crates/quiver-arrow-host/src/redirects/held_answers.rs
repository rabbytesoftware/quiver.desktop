use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::held_answer::HeldAnswer;
use super::is_same_page;
use crate::message::ArrowResponse;

const HELD_FOR: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(crate) struct HeldAnswers(Mutex<HashMap<String, HeldAnswer>>);

impl HeldAnswers {
    pub fn hold(
        &self,
        host: &str,
        address: &str,
        answer: ArrowResponse,
        now: Instant,
    ) {
        let held = HeldAnswer {
            address: address.to_owned(),
            answer,
            since: now,
        };
        let mut answers = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        answers.insert(host.to_owned(), held);
    }

    pub fn take(
        &self,
        host: &str,
        address: &str,
        now: Instant,
    ) -> Option<ArrowResponse> {
        let mut answers = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let held = answers.remove(host)?;
        let is_the_one = is_same_page(&held.address, address)
            && now.saturating_duration_since(held.since) < HELD_FOR;
        is_the_one.then_some(held.answer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST: &str = "ab.localhost";
    const HOME: &str = "arrow-app://ab.localhost/home#top";
    const ASKED: &str = "arrow-app://ab.localhost/home";

    fn answer() -> ArrowResponse {
        ArrowResponse::new(200, b"home".to_vec())
    }

    #[test]
    fn an_answer_is_given_once_and_to_its_own_page_only() {
        let now = Instant::now();
        let held = HeldAnswers::default();
        held.hold(HOST, HOME, answer(), now);
        assert_eq!(held.take("cd.localhost", ASKED, now), None);
        assert_eq!(held.take(HOST, ASKED, now), Some(answer()));
        assert_eq!(held.take(HOST, ASKED, now), None);
    }

    #[test]
    fn a_page_that_went_elsewhere_or_came_late_gets_no_old_answer() {
        let now = Instant::now();
        let held = HeldAnswers::default();
        held.hold(HOST, HOME, answer(), now);
        assert_eq!(held.take(HOST, "arrow-app://ab.localhost/", now), None);
        assert_eq!(held.take(HOST, ASKED, now), None);

        held.hold(HOST, HOME, answer(), now);
        assert_eq!(held.take(HOST, ASKED, now + HELD_FOR), None);
    }
}
