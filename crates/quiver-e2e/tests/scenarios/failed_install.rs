use serde_json::json;

use crate::support::app::App;
use crate::support::checks::runs::wait_ended;
use crate::support::daemon::{enc, Daemon};
use crate::support::env::Env;
use crate::support::home::Home;
use crate::support::lifecycle::register;

const BROKEN: &str = "github.com/rabbytesoftware/e2e-broken";
const PRINTED: [&str; 3] = [
    "line 1 of the installer",
    "line 120 of the installer",
    LAST_LINE,
];
const LAST_LINE: &str = "no compiler was found";

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn an_install_that_fails_shows_what_the_program_said_last() {
    let env = Env::load("failed_install");
    let home = Home::fresh(&env, "failed_install");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let broken = register(&core, BROKEN).await;
    app.click(&format!("sidebar.row.{BROKEN}")).await;
    app.click("arrow.action.install").await;
    let ended = wait_ended(&core, BROKEN, "_install").await;
    assert_eq!(ended["outcome"], "failed", "{ended}");
    let path = format!("/v0/runtime/{}/output?method=install", enc(&broken));
    let output = core.get(&path).await.expect("read the output").json();
    let printed = output["text"].as_str().unwrap_or_default();
    for line in PRINTED {
        assert!(printed.contains(line), "{line:?} isn't in {output}");
    }

    app.matching(json!({"id": "arrow.notice", "label_contains": LAST_LINE}))
        .await;
    app.shot("the-install-failed").await;
}
