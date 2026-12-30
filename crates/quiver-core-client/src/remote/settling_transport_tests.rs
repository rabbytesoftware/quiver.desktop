use futures_util::future::join_all;
use tokio::sync::oneshot;

use super::*;
use crate::remote::look;
use crate::remote::testing::{
    moved_to_https, ok, redirect, Book, DownOrUp, LeavingBook, Seen, TwoWayCore,
};
use crate::remote::HttpsOnly;
use crate::transport::http::test_authority::{TestAuthority, KNOWN};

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
        Self::about(DownOrUp::down().await)
    }

    fn about(computer: DownOrUp) -> Self {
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

fn versions() -> Told {
    ("http", "/versions".to_owned(), false)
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
        versions(),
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
        versions(),
        with_token("http"),
        with_token("http"),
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
    assert!(matches!(refused, Err(Error::Moved)), "{refused:?}");
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.computer.seen(), moved_after_one_refusal("/v0/arrow"));
}

fn moved_after_one_refusal(path: &str) -> [Told; 6] {
    [
        health("http"),
        versions(),
        with_token("http"),
        ("http", path.to_owned(), true),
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
    assert!(matches!(refused.await.err(), Some(Error::Moved)));
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.computer.seen(), moved_after_one_refusal("/v0/arrow"));
}

#[tokio::test]
async fn a_refused_websocket_settles_the_address_again() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_core_over_http().await;
    asking.computer.redirects_to_https();
    let refused = asking.transport.open_ws("/v0/ws").await.err();
    assert!(matches!(refused, Some(Error::Moved)), "{refused:?}");
    assert_eq!(asking.ask().await.unwrap(), 200);
    assert_eq!(asking.computer.seen(), moved_after_one_refusal("/v0/ws"));
}

#[tokio::test]
async fn a_proxy_that_leaves_health_on_http_never_sees_the_token_there() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    asking.computer.redirects_to_https_all_but(&["/v0/health"]);
    assert_eq!(asking.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        versions(),
        health("https"),
        with_token("https"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), [asking.computer.core.address("https")]);
}

const BOTH_QUESTIONS: &[&str] = &["/v0/health", "/versions"];

#[tokio::test]
async fn a_redirect_of_any_request_is_as_good_as_one_of_health() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    asking.computer.redirects_to_https_all_but(BOTH_QUESTIONS);
    assert_eq!(asking.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        versions(),
        with_token("http"),
        health("https"),
        with_token("https"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), [asking.computer.core.address("https")]);
}

#[tokio::test]
async fn a_core_that_moved_is_not_asked_over_http_again_while_https_does_not_answer() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let stranger = TestAuthority::new();
    let asking = Asking::about(DownOrUp::down_and_known_to(&stranger).await);
    asking.computer.redirects_to_https_all_but(BOTH_QUESTIONS);
    for _ in 0..3 {
        assert!(matches!(
            asking.ask().await,
            Err(Error::OnlyOverHttps { .. })
        ));
        let looked = look(&asking.transport).await;
        assert!(matches!(looked, Err(Error::OnlyOverHttps { .. })));
    }
    let wanted = [health("http"), versions(), with_token("http")];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), Vec::<String>::new());
}

const ALL_BUT_PAGES: &[&str] = &["/v0/health", "/versions", "/v0/arrow"];
const PAGE: &str = "/v0/ui/chat/a";

fn page(path: &str) -> Request<Vec<u8>> {
    Request::builder()
        .uri(format!("quiver://localhost{path}"))
        .body(Vec::new())
        .unwrap()
}

#[tokio::test]
async fn a_page_that_redirects_to_a_core_over_https_moves_the_connection() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    asking.computer.redirects_to_https_all_but(ALL_BUT_PAGES);
    let shown = asking.transport.request(page(PAGE)).await.unwrap();
    assert_eq!(shown.status().as_u16(), 200);
    assert_eq!(asking.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        versions(),
        ("http", PAGE.to_owned(), true),
        health("https"),
        health("https"),
        ("https", PAGE.to_owned(), true),
        with_token("https"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), [asking.computer.core.address("https")]);
}

#[tokio::test]
async fn a_page_that_redirects_to_where_no_core_answers_fails_alone_and_gets_no_second_token() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::about(DownOrUp::down_and_known_to(&TestAuthority::new()).await);
    asking.computer.redirects_to_https_all_but(ALL_BUT_PAGES);
    for load in ["", "?again=1"] {
        let refused = asking.transport.request(page(&format!("{PAGE}{load}")));
        assert!(matches!(refused.await, Err(Error::PageMoved)));
    }
    let streamed = asking.transport.request_stream(page(PAGE), A_WHILE);
    assert!(matches!(streamed.await.err(), Some(Error::PageMoved)));
    let opened = asking.transport.open_ws(&format!("{PAGE}?live=1")).await;
    assert!(matches!(opened.err(), Some(Error::PageMoved)));
    assert_eq!(asking.ask().await.unwrap(), 200);
    let wanted = [
        health("http"),
        versions(),
        ("http", PAGE.to_owned(), true),
        with_token("http"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
    assert_eq!(asking.moves(), Vec::<String>::new());
}

fn elsewhere_over_https(seen: &Seen) -> String {
    match (seen.scheme, seen.path()) {
        ("http", "/v0/health" | "/versions") => ok("{}"),
        ("http", _) => redirect(302, "https://127.0.0.1:1/login"),
        _ => "HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\n\r\n".to_owned(),
    }
}

#[tokio::test]
async fn a_core_that_redirects_elsewhere_gets_one_token_over_http_and_is_not_well() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let core = TwoWayCore::start(&KNOWN, elsewhere_over_https).await;
    let book = Arc::new(Book::default());
    let transport = SettlingTransport::new(core.address("http"), "secret".into(), book);
    look(&transport).await.unwrap();
    for _ in 0..3 {
        let refused = transport.request(arrows("GET")).await;
        assert!(matches!(refused, Err(Error::OnlyOverHttps { .. })));
        assert!(look(&transport).await.is_err());
    }
    let seen = core.seen();
    let with_a_token = seen.iter().filter(|seen| seen.has("bearer secret"));
    let with_a_token: Vec<_> = with_a_token
        .map(|seen| (seen.scheme, seen.path()))
        .collect();
    assert_eq!(
        with_a_token,
        [("http", "/v0/health"), ("http", "/v0/arrow")]
    );
}

#[tokio::test]
async fn what_one_remote_learnt_counts_for_another_on_the_same_server() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    asking.computer.redirects_to_https();
    assert_eq!(asking.ask().await.unwrap(), 200);
    let address = asking.computer.core.address("http");
    let other = SettlingTransport::new(address, "secret".into(), asking.book.clone());
    other.request(arrows("GET")).await.unwrap();
    let wanted = [
        health("http"),
        health("https"),
        with_token("https"),
        health("https"),
        with_token("https"),
    ];
    assert_eq!(asking.computer.seen(), wanted);
}

#[tokio::test]
async fn a_settling_over_http_that_ends_after_the_redirect_was_seen_gets_no_token() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let asking = Asking::a_computer_that_is_down().await;
    asking.computer.serves_over_http();
    let address = asking.computer.core.address("http");
    let plain = Arc::new(HttpTransport::new(&address, Some("secret".into())));
    let (end, ended) = oneshot::channel();
    let older: Attempt = async { Ok(ended.await.unwrap()) }.boxed().shared();
    *asking.transport.attempt.lock().unwrap() = Some(older);
    let (answer, ()) = tokio::join!(asking.ask(), async {
        asking.book.https_only.learn(&address);
        end.send(plain).ok();
    });
    assert_eq!(answer.unwrap(), 200);
    let wanted = [health("https"), with_token("https")];
    assert_eq!(asking.computer.seen(), wanted);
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

#[tokio::test]
async fn only_an_address_over_http_that_failed_itself_is_settled_again() {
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
        transport.look_at(used, "/v0/arrow", answer).await.ok();
        assert_eq!(transport.attempt.lock().unwrap().is_some(), is_kept);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_page_that_moved_is_learnt_though_nobody_waits_for_it_any_more() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let (asked, is_asked) = oneshot::channel();
    let (go_on, waits) = oneshot::channel::<()>();
    let held = Mutex::new(Some((asked, waits)));
    let core = TwoWayCore::start(&KNOWN, move |seen| {
        match (seen.scheme, seen.path()) {
            ("http", PAGE) => return moved_to_https(302, seen),
            ("http", _) => return ok("{}"),
            _ => {}
        }
        if let Some((asked, waits)) = held.lock().unwrap().take() {
            asked.send(()).unwrap();
            tokio::task::block_in_place(|| waits.blocking_recv()).unwrap();
        }
        ok("{}")
    })
    .await;
    let https_only = Arc::new(HttpsOnly::default());
    let (book, has_left) = LeavingBook::about(&https_only);
    let address = core.address("http");
    let transport = SettlingTransport::new(address.clone(), "secret".into(), Arc::new(book));
    tokio::select! {
        answer = transport.request(page(PAGE)) => panic!("https still waits: {answer:?}"),
        asked = is_asked => asked.unwrap(),
    }
    drop(transport);
    go_on.send(()).unwrap();
    has_left.await.unwrap();
    assert!(https_only.holds(&address));
}
