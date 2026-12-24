use std::sync::{Arc, Mutex};

use super::{moved_to_https, ok, Seen, TwoWayCore};
use crate::transport::http::test_authority::{TestAuthority, KNOWN};

const MOVED: u16 = 301;

enum OverHttp {
    Nothing,
    Serves,
    RedirectsAllBut(&'static [&'static str]),
}

pub(crate) struct DownOrUp {
    pub core: TwoWayCore,
    over_http: Arc<Mutex<OverHttp>>,
}

impl DownOrUp {
    pub async fn down() -> Self {
        Self::down_and_known_to(&KNOWN).await
    }

    pub async fn down_and_known_to(authority: &TestAuthority) -> Self {
        let over_http = Arc::new(Mutex::new(OverHttp::Nothing));
        let answers = Arc::clone(&over_http);
        let core = TwoWayCore::start(authority, move |seen| {
            answer(seen, &answers.lock().unwrap())
        })
        .await;
        Self { core, over_http }
    }

    pub fn goes_down(&self) {
        *self.over_http.lock().unwrap() = OverHttp::Nothing;
    }

    pub fn serves_over_http(&self) {
        *self.over_http.lock().unwrap() = OverHttp::Serves;
    }

    pub fn redirects_to_https(&self) {
        self.redirects_to_https_all_but(&[]);
    }

    pub fn redirects_to_https_all_but(
        &self,
        kept: &'static [&'static str],
    ) {
        *self.over_http.lock().unwrap() = OverHttp::RedirectsAllBut(kept);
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
    over_http: &OverHttp,
) -> String {
    match (seen.scheme, over_http) {
        ("http", OverHttp::Nothing) => String::new(),
        ("http", OverHttp::RedirectsAllBut(kept)) if !kept.contains(&seen.path()) => {
            moved_to_https(MOVED, seen)
        }
        _ => ok("{}"),
    }
}
