use serde_json::json;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::checks::server::{assert_answers, is_listening, state_of};
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::install;

const CLIENT: &str = "github.com/rabbytesoftware/e2e-needs-service";
const SERVICE: &str = "github.com/rabbytesoftware/e2e-service";
const CLIENT_PORT: &str = "CLIENT_PORT";
const SERVICE_PORT: &str = "SERVICE_PORT";
const CLIENT_NAME: &str = "E2E Needs Service";
const SERVICE_NAME: &str = "E2E Service";

struct Pair {
    _home: Home,
    app: App,
    core: Daemon,
    client: String,
    service: String,
}

impl Pair {
    async fn installed(name: &str) -> Option<Self> {
        let env = Env::load(name)?;
        let home = Home::fresh(&env, name);
        let mut app = App::launch(&env, &home).await;
        app.wait_ready().await;
        let core = Daemon::unix(home.socket());
        let client = install(&core, CLIENT).await;
        let service = wait_arrow(&core, SERVICE, "installed with it", |arrow| {
            arrow.state == "ready"
        })
        .await
        .namespace;
        app.click(&format!("sidebar.row.{CLIENT}")).await;
        Some(Self {
            _home: home,
            app,
            core,
            client,
            service,
        })
    }

    async fn stop_client(&mut self) {
        self.app.click("arrow.action.stop").await;
        wait_arrow(&self.core, &self.client, "stopped", |arrow| {
            arrow.state == "ready"
        })
        .await;
    }
}

#[tokio::test]
async fn one_question_starts_an_arrow_with_its_service_and_stop_ends_both() {
    let Some(mut pair) = Pair::installed("service_beside").await else {
        return;
    };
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
async fn a_service_the_person_started_runs_on_when_the_arrow_stops() {
    let Some(mut pair) = Pair::installed("service_first").await else {
        return;
    };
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
    assert_eq!(state_of(&pair.core, &pair.service).await, "running");
    assert!(is_listening(port).await, "the service stopped too");
    pair.app.shot("service-runs-on").await;
}
