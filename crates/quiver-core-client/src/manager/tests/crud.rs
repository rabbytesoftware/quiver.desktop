use super::*;
use crate::remote::two_way_core::{moved_to_https, ok, Seen, TwoWayCore};
use crate::transport::http::test_authority::{TestAuthority, KNOWN};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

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
    change_remote_configs(h.settings.as_ref(), |saved| {
        *saved = configs.to_vec();
        Ok(())
    })
    .unwrap();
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

/// Pairing a new remote: redeem the code, keep the token in the secret store
/// (never in the saved config), save the connection and announce the change.
#[tokio::test]
async fn adding_a_connection_redeems_the_code_and_stores_the_token_apart() {
    let _serialised = crate::FD_TESTS.lock().await;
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
    let saved = load_remote_configs(h.settings.as_ref());
    assert_eq!(saved, vec![config]);
    assert!(!serde_json::to_string(&saved)
        .unwrap()
        .contains("secret-token"));
    assert_eq!(h.events.changes.lock().unwrap().len(), 1);
    // The same device id is reused by every later pairing.
    assert_eq!(
        device_id(h.settings.as_ref()).unwrap(),
        device_id(h.settings.as_ref()).unwrap()
    );
}

#[tokio::test]
async fn a_refused_pairing_code_saves_nothing() {
    let _serialised = crate::FD_TESTS.lock().await;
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

    assert!(matches!(err, Error::Pairing(_)), "got {err:?}");
    assert!(load_remote_configs(h.settings.as_ref()).is_empty());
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
    let _serialised = crate::FD_TESTS.lock().await;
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

#[tokio::test]
async fn a_saved_http_remote_that_moved_is_saved_and_reached_over_https_from_then_on() {
    let _serialised = crate::FD_TESTS.lock().await;
    let core = TwoWayCore::start(&KNOWN, core_behind_https).await;
    let h = local_harness();
    let old = saved_remote(&h, core.address("http"));

    h.manager.switch_connection(&old.id).await.unwrap();
    h.manager.switch_connection(&old.id).await.unwrap();

    let moved = ConnectionConfig {
        url: Some(core.address("https")),
        ..old
    };
    assert_eq!(
        load_remote_configs(h.settings.as_ref()),
        vec![moved.clone()]
    );
    let told = h.events.changes.lock().unwrap().clone();
    assert_eq!(told.len(), 1);
    assert!(told[0].connections.contains(&moved));
    let over_http = asked(&core).into_iter().filter(|(way, _)| *way == "http");
    assert_eq!(over_http.count(), 1);
    assert!(!told_over_http(&core));
}

#[tokio::test]
async fn a_saved_http_remote_that_is_down_is_switched_to_and_reached_when_it_is_back() {
    let _serialised = crate::FD_TESTS.lock().await;
    let is_up = Arc::new(AtomicBool::new(false));
    let answers = Arc::clone(&is_up);
    let core = TwoWayCore::start(&KNOWN, move |seen| match answers.load(Ordering::Relaxed) {
        true => core_behind_https(seen),
        false => String::new(),
    })
    .await;
    let h = local_harness();
    let old = saved_remote(&h, core.address("http"));

    h.manager.switch_connection(&old.id).await.unwrap();
    assert_eq!(active_id(&h.manager).await, old.id);
    let while_down = asked(&core);
    let health = ("http", "/v0/health".to_owned());
    assert!(while_down.iter().all(|seen| *seen == health));

    is_up.store(true, Ordering::Relaxed);
    let request = ::http::Request::builder()
        .uri("quiver://localhost/v0/arrow")
        .body(Vec::new())
        .unwrap();
    let transport = h.manager.transport().await;
    let answer = transport.request(request).await.unwrap();
    assert_eq!(answer.status().as_u16(), 200);
    let saved = load_remote_configs(h.settings.as_ref());
    assert_eq!(saved[0].url, Some(core.address("https")));
    assert_eq!(h.manager.get_connections().await.connections[1], saved[0]);
    assert!(!told_over_http(&core));
}

#[tokio::test]
async fn a_core_nobody_vouches_for_gets_no_code_and_no_token() {
    let _serialised = crate::FD_TESTS.lock().await;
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
    assert_eq!(load_remote_configs(h.settings.as_ref()), vec![old]);
    let health = ("http", "/v0/health".to_owned());
    assert_eq!(asked(&core), vec![health.clone(), health]);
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
