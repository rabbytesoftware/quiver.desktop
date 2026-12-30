use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use tokio::sync::{mpsc, oneshot};
use tokio::task::block_in_place;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;
use crate::remote::testing::{moved_to_https, ok, DownOrUp, Seen, TwoWayCore};
use crate::transport::http::test_authority::{TestAuthority, KNOWN};
use crate::Error;

fn remote(
    id: &str,
    name: &str,
) -> ConnectionConfig {
    ConnectionConfig {
        id: id.into(),
        name: name.into(),
        kind: ConnectionKind::Remote,
        url: Some(format!("http://{id}.example")),
        api_version: "v0".into(),
    }
}

fn local_harness() -> Harness {
    harness(
        StubConnection::boxed("local", Arc::new(AtomicBool::new(false))),
        None,
    )
}

fn save(
    h: &Harness,
    configs: &[ConnectionConfig],
) {
    let change = h.manager.remotes.change(|saved| {
        *saved = configs.to_vec();
        Ok(())
    });
    change.unwrap();
}

#[tokio::test]
async fn the_local_connection_cannot_be_removed_or_renamed() {
    let h = local_harness();
    assert!(matches!(
        h.manager.remove_connection("local").await,
        Err(Error::CannotRemoveLocal)
    ));
    assert!(matches!(
        h.manager.rename_connection("local", "x".into()).await,
        Err(Error::CannotRenameLocal)
    ));
}

#[tokio::test]
async fn removing_a_saved_connection_forgets_it_and_its_token_and_tells_the_host() {
    let h = local_harness();
    save(&h, &[remote("a", "A"), remote("b", "B")]);
    h.secrets.set("a", "tok").unwrap();

    h.manager.remove_connection("a").await.unwrap();

    let state = h.manager.get_connections().await;
    let ids: Vec<&str> = state.connections.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["local", "b"]);
    assert!(h.secrets.get("a").is_err());
    assert_eq!(h.events.changes.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn renaming_a_saved_connection_persists_and_tells_the_host() {
    let h = local_harness();
    save(&h, &[remote("a", "A")]);

    h.manager
        .rename_connection("a", "Renamed".into())
        .await
        .unwrap();

    let state = h.manager.get_connections().await;
    assert_eq!(state.connections[1].name, "Renamed");
    assert_eq!(h.events.changes.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn renaming_an_unknown_connection_is_an_error() {
    let h = local_harness();
    let err = h
        .manager
        .rename_connection("nope", "x".into())
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "connection nope not found");
}

#[tokio::test]
async fn switching_to_an_unknown_connection_changes_nothing() {
    let h = local_harness();
    let err = h.manager.switch_connection("nope").await.unwrap_err();
    assert_eq!(err.to_string(), "connection nope not found");
    assert_eq!(active_id(&h.manager).await, "local");
}

#[tokio::test]
async fn adding_a_connection_redeems_the_code_and_stores_the_token_apart() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v0/health"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v0/auth/pairing/redeem"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "success": true, "error": null, "data": { "token": "secret-token" }
        })))
        .expect(1)
        .mount(&server)
        .await;
    let h = local_harness();

    let config = h
        .manager
        .add_connection("Lab".into(), server.uri(), "123456".into())
        .await
        .unwrap();

    assert_eq!(config.kind, ConnectionKind::Remote);
    assert_eq!(h.secrets.get(&config.id).unwrap(), "secret-token");
    let saved = h.manager.remotes.all();
    assert_eq!(saved, vec![config]);
    assert!(!serde_json::to_string(&saved)
        .unwrap()
        .contains("secret-token"));
    assert_eq!(h.events.changes.lock().unwrap().len(), 1);
    assert_eq!(
        device_id(h.settings.as_ref()).unwrap(),
        device_id(h.settings.as_ref()).unwrap()
    );
}

#[tokio::test]
async fn a_refused_pairing_code_saves_nothing() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v0/health"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(403))
        .mount(&server)
        .await;
    let h = local_harness();

    let err = h
        .manager
        .add_connection("Lab".into(), server.uri(), "bad".into())
        .await
        .unwrap_err();

    assert!(matches!(err, Error::PairingRefused(_)), "got {err:?}");
    assert!(h.manager.remotes.all().is_empty());
    assert!(h.events.changes.lock().unwrap().is_empty());
}

fn core_behind_https(seen: &Seen) -> String {
    if seen.scheme == "http" {
        return moved_to_https(301, seen);
    }
    match seen.path() {
        "/v0/auth/pairing/redeem" => ok(r#"{"data":{"token":"secret-token"}}"#),
        _ => ok("{}"),
    }
}

fn asked(core: &TwoWayCore) -> Vec<(&'static str, String)> {
    let seen = core.seen();
    seen.iter()
        .map(|seen| (seen.scheme, seen.path().to_owned()))
        .collect()
}

fn told_over_http(core: &TwoWayCore) -> bool {
    let secrets = ["authorization", "secret-token", "123456"];
    core.seen()
        .iter()
        .filter(|seen| seen.scheme == "http")
        .any(|seen| secrets.iter().any(|secret| seen.has(secret)))
}

#[tokio::test]
async fn a_code_and_a_token_go_only_to_the_https_address_a_core_moved_to() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let core = TwoWayCore::start(&KNOWN, core_behind_https).await;
    let h = local_harness();

    let added = h
        .manager
        .add_connection("Lab".into(), core.address("http"), "123456".into())
        .await
        .unwrap();
    assert_eq!(added.url, Some(core.address("https")));
    h.manager.switch_connection(&added.id).await.unwrap();

    let wanted = [
        ("http", "/v0/health"),
        ("https", "/v0/health"),
        ("https", "/v0/auth/pairing/redeem"),
        ("https", "/versions"),
        ("https", "/versions"),
        ("https", "/v0/health"),
    ];
    assert_eq!(
        asked(&core),
        wanted.map(|(way, path)| (way, path.to_owned()))
    );
    assert!(!told_over_http(&core));
}

fn only_the_code_is_redirected(seen: &Seen) -> String {
    match (seen.scheme, seen.path()) {
        ("http", "/v0/auth/pairing/redeem") => moved_to_https(307, seen),
        (_, "/v0/auth/pairing/redeem") => ok(r#"{"data":{"token":"secret-token"}}"#),
        _ => ok("{}"),
    }
}

fn codes_over_http(core: &TwoWayCore) -> usize {
    let seen = core.seen();
    let over_http = seen.iter().filter(|seen| seen.scheme == "http");
    over_http.filter(|seen| seen.has("123456")).count()
}

#[tokio::test]
async fn a_code_that_is_redirected_is_redeemed_over_https_and_never_twice_over_http() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let core = TwoWayCore::start(&KNOWN, only_the_code_is_redirected).await;
    let h = local_harness();
    for _ in 0..2 {
        let added = h
            .manager
            .add_connection("Lab".into(), core.address("http"), "123456".into())
            .await
            .unwrap();
        assert_eq!(added.url, Some(core.address("https")));
    }
    assert_eq!(codes_over_http(&core), 1);
    let checked = h.manager.check_remote_health(&core.address("http")).await;
    assert_eq!(checked.unwrap(), core.address("https"));
    let over_http = asked(&core).into_iter().filter(|(way, _)| *way == "http");
    assert_eq!(over_http.count(), 3);
}

#[tokio::test]
async fn a_code_redirected_to_a_core_nobody_vouches_for_goes_no_further() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let core = TwoWayCore::start(&TestAuthority::new(), only_the_code_is_redirected).await;
    let h = local_harness();
    for _ in 0..2 {
        let added = h
            .manager
            .add_connection("Lab".into(), core.address("http"), "123456".into())
            .await;
        assert!(matches!(added, Err(Error::Certificate { .. })), "{added:?}");
    }
    assert_eq!(codes_over_http(&core), 1);
    assert_eq!(h.manager.remotes.all(), Vec::new());
}

#[tokio::test]
async fn a_saved_http_remote_that_moved_is_saved_and_reached_over_https_from_then_on() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let core = TwoWayCore::start(&KNOWN, core_behind_https).await;
    let h = local_harness();
    let old = saved_remote(&h, core.address("http"));

    h.manager.switch_connection(&old.id).await.unwrap();
    h.manager.switch_connection(&old.id).await.unwrap();

    let moved = ConnectionConfig {
        url: Some(core.address("https")),
        ..old
    };
    assert_eq!(h.manager.remotes.all(), vec![moved.clone()]);
    let told = h.events.changes.lock().unwrap().clone();
    let has_moved = |state: &ConnectionsState| state.connections.contains(&moved);
    assert_eq!(
        told.iter().map(has_moved).collect::<Vec<_>>(),
        [true, true],
        "the move and one switch, for the second finds the host in place"
    );
    let over_http = asked(&core).into_iter().filter(|(way, _)| *way == "http");
    assert_eq!(over_http.count(), 1);
    assert!(!told_over_http(&core));
}

#[tokio::test]
async fn a_saved_http_remote_that_is_down_is_switched_to_and_reached_when_it_is_back() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let computer = DownOrUp::down().await;
    let h = local_harness();
    let old = saved_remote(&h, computer.core.address("http"));

    h.manager.switch_connection(&old.id).await.unwrap();
    assert_eq!(active_id(&h.manager).await, old.id);
    let while_down = asked(&computer.core);
    let health = ("http", "/v0/health".to_owned());
    assert!(while_down.iter().all(|seen| *seen == health));

    computer.redirects_to_https();
    let request = ::http::Request::builder()
        .uri("quiver://localhost/v0/arrow")
        .body(Vec::new())
        .unwrap();
    let transport = h.manager.transport().await;
    let answer = transport.request(request).await.unwrap();
    assert_eq!(answer.status().as_u16(), 200);
    let saved = h.manager.remotes.all();
    assert_eq!(saved[0].url, Some(computer.core.address("https")));
    assert_eq!(h.manager.get_connections().await.connections[1], saved[0]);
    assert!(!told_over_http(&computer.core));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_remote_removed_while_a_switch_to_it_settles_is_not_installed() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let h = Arc::new(local_harness());
    let (asked, mut is_asked) = mpsc::unbounded_channel();
    let removed = Arc::new(Mutex::new(None::<oneshot::Receiver<()>>));
    let wait = Arc::clone(&removed);
    let core = TwoWayCore::start(&KNOWN, move |_| {
        asked.send(()).unwrap();
        let wait = wait.lock().unwrap().take();
        if let Some(wait) = wait {
            block_in_place(|| wait.blocking_recv()).unwrap();
        }
        ok("{}")
    })
    .await;
    let old = saved_remote(&h, core.address("http"));
    let (go_on, waits) = oneshot::channel();
    *removed.lock().unwrap() = Some(waits);

    let switching = tokio::spawn({
        let h = Arc::clone(&h);
        async move { h.manager.switch_connection("lab").await }
    });
    is_asked.recv().await.unwrap();
    h.manager.remove_connection(&old.id).await.unwrap();

    let switched = switching.await.unwrap().unwrap_err().to_string();
    go_on.send(()).unwrap();
    assert_eq!(switched, "connection lab not found");
    assert_eq!(active_id(&h.manager).await, "local");
    assert_eq!(h.events.told(), ["local"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_address_that_moves_while_the_switch_is_dropped_is_saved_all_the_same() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let h = Arc::new(local_harness());
    let (asked, mut is_asked) = mpsc::unbounded_channel();
    let (go_on, waits) = oneshot::channel::<()>();
    let waits = Mutex::new(Some(waits));
    let core = TwoWayCore::start(&KNOWN, move |seen| {
        if seen.scheme == "http" {
            return moved_to_https(301, seen);
        }
        asked.send(()).unwrap();
        let wait = waits.lock().unwrap().take();
        if let Some(wait) = wait {
            block_in_place(|| wait.blocking_recv()).unwrap();
        }
        ok("{}")
    })
    .await;
    saved_remote(&h, core.address("http"));
    let switching = tokio::spawn({
        let h = Arc::clone(&h);
        async move { h.manager.switch_connection("lab").await }
    });
    is_asked.recv().await.unwrap();

    h.manager.switch_connection("local").await.unwrap();
    let dropped = switching.await.unwrap();
    assert!(matches!(dropped, Err(Error::Superseded)), "{dropped:?}");
    go_on.send(()).unwrap();

    let told = h.events.told_all(3).await;
    assert_eq!(told, ["Starting", "Ready", "local"]);
    assert_eq!(h.manager.remotes.all()[0].url, Some(core.address("https")));
    assert!(!told_over_http(&core));
}

#[tokio::test]
async fn a_core_nobody_vouches_for_gets_no_code_and_no_token() {
    let _serialised = crate::SOCKET_TESTS.lock().await;
    let core = TwoWayCore::start(&TestAuthority::new(), core_behind_https).await;
    let h = local_harness();
    let old = saved_remote(&h, core.address("http"));

    let added = h
        .manager
        .add_connection("Lab".into(), core.address("http"), "123456".into())
        .await;
    assert!(matches!(added, Err(Error::Certificate { .. })), "{added:?}");
    let switched = h.manager.switch_connection(&old.id).await;
    assert!(
        matches!(switched, Err(Error::Certificate { .. })),
        "{switched:?}"
    );

    assert_eq!(active_id(&h.manager).await, "local");
    assert_eq!(h.manager.remotes.all(), vec![old]);
    assert_eq!(asked(&core), vec![("http", "/v0/health".to_owned())]);
    assert!(!told_over_http(&core));
}

fn saved_remote(
    h: &Harness,
    address: String,
) -> ConnectionConfig {
    let config = ConnectionConfig {
        url: Some(address),
        ..remote("lab", "Lab")
    };
    save(h, std::slice::from_ref(&config));
    h.secrets.set("lab", "secret-token").unwrap();
    config
}
