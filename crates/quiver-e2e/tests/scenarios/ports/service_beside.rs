use serde_json::json;

use crate::support::arrows::wait_arrow;
use crate::support::checks::server::{assert_answers, is_listening};

#[path = "pair.rs"]
mod pair;

use pair::{Pair, CLIENT, SERVICE};

const CLIENT_PORT: &str = "CLIENT_PORT";
const SERVICE_PORT: &str = "SERVICE_PORT";
const CLIENT_NAME: &str = "E2E Needs Service";
const SERVICE_NAME: &str = "E2E Service";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn one_question_starts_an_arrow_with_its_service_and_stop_ends_both() {
    let mut pair = Pair::installed("service_beside").await;
    pair.app.click("arrow.action.start").await;
    pair.app.node("consent").await;
    let own = format!("consent.port.{CLIENT_PORT}");
    assert_eq!(pair.app.node(&own).await.state, "");
    let beside = format!("consent.port.{SERVICE_PORT}");
    let named = pair.app.node(&beside).await.state;
    assert!(named.contains(SERVICE_NAME), "whose port is it? {named:?}");
    pair.app.shot("both-ports").await;
    pair.app.click("consent.confirm").await;
    pair.app.node("arrow.action.stop").await;
    assert!(
        pair.app.find("consent").await.is_none(),
        "a second question"
    );
    let ports = [
        assert_answers(&pair.core, &pair.client, CLIENT_PORT).await,
        assert_answers(&pair.core, &pair.service, SERVICE_PORT).await,
    ];

    pair.stop_client().await;
    wait_arrow(&pair.core, &pair.service, "stopped with it", |service| {
        service.state == "ready"
    })
    .await;
    for port in ports {
        assert!(!is_listening(port).await, "{port} still answers");
    }
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_service_that_runs_already_is_used_and_stops_with_the_arrow() {
    let mut pair = Pair::installed("service_first").await;
    pair.app.enter_text("sidebar.search", SERVICE).await;
    let banner = json!({"id": "arrow.hero.banner", "label_contains": SERVICE_NAME});
    pair.app.matching(banner).await;
    pair.app.click("arrow.action.add-to-library").await;
    pair.app.click("arrow.action.start").await;
    pair.app.click("consent.confirm").await;
    pair.app.node("arrow.action.stop").await;
    let port = assert_answers(&pair.core, &pair.service, SERVICE_PORT).await;

    pair.app.click(&format!("sidebar.row.{CLIENT}")).await;
    let banner = json!({"id": "arrow.hero.banner", "label_contains": CLIENT_NAME});
    pair.app.matching(banner).await;
    pair.app.click("arrow.action.start").await;
    pair.app.click("consent.confirm").await;
    pair.app.node("arrow.action.stop").await;
    assert_answers(&pair.core, &pair.client, CLIENT_PORT).await;

    pair.stop_client().await;
    wait_arrow(&pair.core, &pair.service, "stopped with it", |service| {
        service.state == "ready"
    })
    .await;
    assert!(!is_listening(port).await, "{port} still answers");
}
