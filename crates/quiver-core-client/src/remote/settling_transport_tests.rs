use std::sync::atomic::{AtomicU16, Ordering};

use futures_util::future::join_all;

use super::*;
use crate::remote::two_way_core::{moved_to_https, ok, Seen, TwoWayCore};
use crate::transport::http::test_authority::KNOWN;

const NO_ANSWER: u16 = 0;

#[derive(Default)]
struct Book(Mutex<Vec<String>>);

impl AddressBook for Book {
    fn moved_to(
        &self,
        address: &str,
    ) -> Result<()> {
        self.0.lock().unwrap().push(address.to_owned());
        Ok(())
    }
}

struct Setup {
    core: TwoWayCore,
    over_http: Arc<AtomicU16>,
    book: Arc<Book>,
    transport: SettlingTransport,
}

impl Setup {
    async fn new() -> Self {
        let over_http = Arc::new(AtomicU16::new(NO_ANSWER));
        let answers = Arc::clone(&over_http);
        let core = TwoWayCore::start(&KNOWN, move |seen| answer(seen, &answers)).await;
        let book = Arc::new(Book::default());
        let address = core.address("http");
        let transport = SettlingTransport::new(address, "secret".into(), book.clone());
        Self {
            core,
            over_http,
            book,
            transport,
        }
    }

    fn now_answers(
        &self,
        over_http: u16,
    ) {
        self.over_http.store(over_http, Ordering::Relaxed);
    }

    async fn ask(&self) -> Result<u16> {
        let request = Request::builder()
            .uri("quiver://localhost/v0/arrow")
            .body(Vec::new())
            .unwrap();
        let answer = self.transport.request(request).await?;
        Ok(answer.status().as_u16())
    }

    fn seen(&self) -> Vec<(&'static str, String, bool)> {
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
        ("http", 301) => moved_to_https(301, seen),
        _ => ok("{}"),
    }
}

fn health(scheme: &'static str) -> (&'static str, String, bool) {
    (scheme, "/v0/health".to_owned(), false)
}

fn with_token(scheme: &'static str) -> (&'static str, String, bool) {
    (scheme, "/v0/arrow".to_owned(), true)
}

#[tokio::test]
async fn a_core_that_was_down_is_used_over_http_once_it_answers_there() {
    let _serialised = crate::FD_TESTS.lock().await;
    let setup = Setup::new().await;
    assert!(setup.ask().await.is_err());
    assert!(setup.ask().await.is_err());
    assert_eq!(setup.seen(), [health("http"), health("http")]);

    setup.now_answers(200);
    assert_eq!(setup.ask().await.unwrap(), 200);
    assert_eq!(setup.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        health("http"),
        health("http"),
        with_token("http"),
        with_token("http"),
    ];
    assert_eq!(setup.seen(), wanted);
    assert!(setup.book.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_core_that_was_down_is_used_over_https_once_it_redirects_there() {
    let _serialised = crate::FD_TESTS.lock().await;
    let setup = Setup::new().await;
    assert!(setup.ask().await.is_err());

    setup.now_answers(301);
    assert_eq!(setup.ask().await.unwrap(), 200);
    setup.now_answers(NO_ANSWER);
    assert_eq!(setup.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        health("http"),
        health("https"),
        with_token("https"),
        with_token("https"),
    ];
    assert_eq!(setup.seen(), wanted);
    let moved = setup.book.0.lock().unwrap().clone();
    assert_eq!(moved, [setup.core.address("https")]);
}

#[tokio::test]
async fn requests_that_come_together_settle_the_address_once() {
    let _serialised = crate::FD_TESTS.lock().await;
    let setup = Setup::new().await;
    setup.now_answers(200);
    let answers = join_all([setup.ask(), setup.ask(), setup.ask()]).await;
    assert!(answers.iter().all(Result::is_ok));
    let asked = setup
        .seen()
        .into_iter()
        .filter(|seen| *seen == health("http"));
    assert_eq!(asked.count(), 1);
}

fn settled_on(used: &Arc<HttpTransport>) -> SettlingTransport {
    let settled = Arc::clone(used);
    let attempt: Attempt = async { Ok(settled) }.boxed().shared();
    assert!(attempt.clone().now_or_never().is_some());
    let book = Arc::new(Book::default());
    let transport = SettlingTransport::new("http://h".into(), "secret".into(), book);
    *transport.attempt.lock().unwrap() = Some(attempt);
    transport
}

#[test]
fn only_a_core_that_went_away_over_http_is_asked_again_before_the_next_token() {
    let plain = Arc::new(HttpTransport::new("http://h", None));
    let secure = Arc::new(HttpTransport::new("https://h", None));
    let gone = || Error::Connect("gone".into());
    let odd = || Error::Protocol("odd".into());
    for (settled, used, error, is_kept) in [
        (&plain, &plain, gone(), false),
        (&plain, &plain, odd(), true),
        (&secure, &secure, gone(), true),
        (&secure, &plain, gone(), true),
    ] {
        let transport = settled_on(settled);
        transport.look_at::<()>(used, Err(error)).unwrap_err();
        assert_eq!(transport.attempt.lock().unwrap().is_some(), is_kept);
    }
}
