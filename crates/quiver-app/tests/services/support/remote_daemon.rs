use serde_json::{json, Value};
use wiremock::matchers::{any, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const OK: u16 = 200;

pub async fn remote_daemon() -> MockServer {
    let server = MockServer::start().await;
    let token = json!({"success": true, "data": {"token": "remote-token"}});
    let versions = json!({"success": true, "data": {"api": {"supported": ["v0"]}}});
    for (asked_with, asked_for, answer) in [
        ("POST", "/v0/auth/pairing/redeem", token),
        ("GET", "/versions", versions),
        ("GET", "/v0/health", json!({"status": "ok"})),
    ] {
        Mock::given(method(asked_with))
            .and(path(asked_for))
            .respond_with(answered(answer))
            .mount(&server)
            .await;
    }
    Mock::given(any())
        .respond_with(answered(json!({"success": true, "data": null})))
        .mount(&server)
        .await;
    server
}

fn answered(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(OK).set_body_json(body)
}
