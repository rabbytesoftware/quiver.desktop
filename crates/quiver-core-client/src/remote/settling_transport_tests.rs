use futures_util::future::join_all;

use super::*;
use crate::remote::testing::{Book, DownOrUp};

type Told = (&'static str, String, bool);

const A_WHILE: Duration = Duration::from_secs(60);

struct Asking {
    computer: DownOrUp,
    book: Arc<Book>,
    transport: SettlingTransport,
}

fn arrows(method: &str) -> Request<Vec<u8>> {
    Request::builder()
        .method(method)
        .uri("quiver://localhost/v0/arrow")
        .body(Vec::new())
        .unwrap()
}

impl Asking {
    async fn a_computer_that_is_down() -> Self {
        let computer = DownOrUp::down().await;
        let book = Arc::new(Book::default());
        let address = format!("{}/", computer.core.address("http"));
        let transport = SettlingTransport::new(address, "secret".into(), book.clone());
        Self {
            computer,
            book,
            transport,
        }
    }

    async fn a_core_over_http() -> Self {
        let asking = Self::a_computer_that_is_down().await;
        asking.computer.serves_over_http();
        assert_eq!(asking.ask().await.unwrap(), 200);
        asking
    }

    async fn ask(&self) -> Result<u16> {
        let answer = self.transport.request(arrows("GET")).await?;
        Ok(answer.status().as_u16())
    }

    fn moves(&self) -> Vec<String> {
        self.book.moves()
    }
}

fn health(scheme: &'static str) -> Told {
    (scheme, "/v0/health".to_owned(), false)
}

fn with_token(scheme: &'static str) -> Told {
    (scheme, "/v0/arrow".to_owned(), true)
}

#[tokio::test]
async fn a_core_that_was_down_is_used_over_http_once_it_answers_there() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    assert!(asking.ask().await.is_err());
    assert!(asking.ask().await.is_err());
    assert_eq!(asking.computer.seen(), [health("http"), health("http")]);

    asking.computer.serves_over_http();
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        health("http"),
        health("http"),
        with_token("http"),
        with_token("http"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), Vec::<String>::new());
}

#[tokio::test]
async fn a_core_that_was_down_is_used_over_https_once_it_redirects_there() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    assert!(asking.ask().await.is_err());

    asking.computer.redirects_to_https();
    assert_eq!(asking.ask().await.unwrap(), 200);
    asking.computer.goes_down();
    assert_eq!(asking.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        health("http"),
        health("https"),
        with_token("https"),
        with_token("https"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), [asking.computer.core.address("https")]);
}

#[tokio::test]
async fn a_core_that_begins_to_redirect_gets_the_next_token_over_https() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_core_over_http().await;
    asking.computer.redirects_to_https();
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        with_token("http"),
        with_token("http"),
        health("http"),
        health("https"),
        with_token("https"),
        with_token("https"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), [asking.computer.core.address("https")]);
}

#[tokio::test]
async fn what_changes_something_is_not_sent_twice_when_the_core_begins_to_redirect() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_core_over_http().await;
    asking.computer.redirects_to_https();
    let refused = asking.transport.request(arrows("POST")).await;
    assert!(matches!(refused, Err(Error::Moved(_))), "{refused:?}");
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.computer.seen(), moved_after_one_refusal("/v0/arrow"));
}

fn moved_after_one_refusal(path: &str) -> [Told; 6] {
    [
        health("http"),
        with_token("http"),
        ("http", path.to_owned(), true),
        health("http"),
        health("https"),
        with_token("https"),
    ]
}

#[tokio::test]
async fn a_stream_that_is_redirected_settles_the_address_again() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_core_over_http().await;
    asking.computer.redirects_to_https();
    let refused = asking.transport.request_stream(arrows("POST"), A_WHILE);
    assert!(matches!(refused.await.err(), Some(Error::Moved(_))));
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.computer.seen(), moved_after_one_refusal("/v0/arrow"));
}

#[tokio::test]
async fn a_refused_websocket_settles_the_address_again() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_core_over_http().await;
    asking.computer.redirects_to_https();
    assert!(asking.transport.open_ws("/v0/ws").await.is_err());
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.computer.seen(), moved_after_one_refusal("/v0/ws"));
}

#[tokio::test]
async fn requests_that_come_together_settle_the_address_once() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    asking.computer.serves_over_http();
    let answers = join_all([asking.ask(), asking.ask(), asking.ask()]).await;
    assert!(answers.iter().all(Result::is_ok));
    let seen = asking.computer.seen();
    let settled = seen.iter().filter(|seen| **seen == health("http"));
    assert_eq!(settled.count(), 1);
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
fn only_an_address_over_http_that_failed_itself_is_settled_again() {
    let plain = Arc::new(HttpTransport::new("http://h", None));
    let secure = Arc::new(HttpTransport::new("https://h", None));
    let gone = || Err(Error::Connect("gone".into()));
    for (settled, used, answer, is_kept) in [
        (&plain, &plain, gone(), false),
        (&plain, &plain, Ok(()), true),
        (&secure, &secure, gone(), true),
        (&secure, &plain, gone(), true),
    ] {
        let transport = settled_on(settled);
        transport.look_at(used, answer).ok();
        assert_eq!(transport.attempt.lock().unwrap().is_some(), is_kept);
    }
}
