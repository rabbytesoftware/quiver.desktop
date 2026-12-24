#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use quiver_core_client::{AddressBook, HttpsOnly, QuiverConnection, RemoteConnection};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[derive(Default)]
struct NoBook(HttpsOnly);

impl AddressBook for NoBook {
    fn moved_to(
        &self,
        address: &str,
    ) -> quiver_core_client::Result<()> {
        panic!("nothing moved to {address}")
    }

    fn https_only(&self) -> &HttpsOnly {
        &self.0
    }
}

#[tokio::test]
async fn version_negotiation_picks_supported_version() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v0/health"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "success": true,
            "data": {
            "version": "26.5.0",
            "build_id": "33",
            "api": {
                "supported": ["v0"],
                "latest": "v0",
                "min_client_version": "1.0.0"
            }
            }
        })))
        .mount(&server)
        .await;

    let conn = RemoteConnection::new(
        "id".into(),
        "name".into(),
        server.uri(),
        "secret".into(),
        Arc::new(NoBook::default()),
    )
    .await
    .unwrap();

    assert_eq!(conn.config().api_version, "v0");
    let asked = server.received_requests().await.unwrap();
    let asked: Vec<(&str, bool)> = asked
        .iter()
        .map(|request| {
            let has_token = request.headers.contains_key("authorization");
            (request.url.path(), has_token)
        })
        .collect();
    let wanted = [
        ("/v0/health", false),
        ("/versions", false),
        ("/versions", true),
    ];
    assert_eq!(asked, wanted);
}
