use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::checks::server::{assert_answers, is_listening, state_of};
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::install;

const SERVER: &str = "github.com/rabbytesoftware/e2e-server";
const PORT: &str = "GAME_PORT";
const USUAL: u16 = 40311;

#[tokio::test]
async fn a_server_asks_once_before_it_opens_its_port() {
    let Some(env) = Env::load("server_port") else {
        return;
    };
    let home = Home::fresh(&env, "server_port");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let server = install(&core, SERVER).await;
    app.click(&format!("sidebar.row.{SERVER}")).await;

    app.click("arrow.action.start").await;
    app.node("consent").await;
    let asked = app.node(&format!("consent.port.{PORT}")).await;
    assert_eq!((asked.label.as_str(), asked.state.as_str()), (PORT, ""));
    app.shot("the-question").await;
    app.click("consent.cancel").await;
    app.gone("consent").await;
    app.node("arrow.action.start").await;
    assert_eq!(state_of(&core, &server).await, "ready");
    assert!(!is_listening(USUAL).await, "it runs after a No");

    app.click("arrow.action.start").await;
    app.click("consent.confirm").await;
    app.node("arrow.action.stop").await;
    let port = assert_answers(&core, &server, PORT).await;
    app.shot("running").await;

    app.click("arrow.action.stop").await;
    wait_arrow(&core, &server, "stopped", |arrow| arrow.state == "ready").await;
    assert!(!is_listening(port).await, "it answers after Stop");

    app.click("arrow.action.start").await;
    app.node("arrow.action.stop").await;
    assert!(app.find("consent").await.is_none(), "it asked again");
    assert_eq!(assert_answers(&core, &server, PORT).await, port);

    app.click("arrow.action.stop").await;
    wait_arrow(&core, &server, "stopped", |arrow| arrow.state == "ready").await;
}
