use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;

use super::{moved_to_https, ok, Seen, TwoWayCore};
use crate::transport::http::test_authority::KNOWN;

const NO_ANSWER: u16 = 0;
const MOVED: u16 = 301;

pub(crate) struct DownOrUp {
    pub core: TwoWayCore,
    over_http: Arc<AtomicU16>,
}

impl DownOrUp {
    pub async fn down() -> Self {
        let over_http = Arc::new(AtomicU16::new(NO_ANSWER));
        let answers = Arc::clone(&over_http);
        let core = TwoWayCore::start(&KNOWN, move |seen| answer(seen, &answers)).await;
        Self { core, over_http }
    }

    pub fn goes_down(&self) {
        self.answers_over_http(NO_ANSWER);
    }

    pub fn serves_over_http(&self) {
        self.answers_over_http(200);
    }

    pub fn redirects_to_https(&self) {
        self.answers_over_http(MOVED);
    }

    fn answers_over_http(
        &self,
        status: u16,
    ) {
        self.over_http.store(status, Ordering::Relaxed);
    }

    pub fn seen(&self) -> Vec<(&'static str, String, bool)> {
        let seen = self.core.seen();
        seen.iter()
            .map(|seen| {
                let has_token = seen.has("bearer secret");
                (seen.scheme, seen.path().to_owned(), has_token)
            })
            .collect()
    }
}

fn answer(
    seen: &Seen,
    over_http: &AtomicU16,
) -> String {
    match (seen.scheme, over_http.load(Ordering::Relaxed)) {
        ("http", NO_ANSWER) => String::new(),
        ("http", MOVED) => moved_to_https(MOVED, seen),
        _ => ok("{}"),
    }
}
