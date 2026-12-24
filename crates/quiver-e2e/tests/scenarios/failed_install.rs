use std::process::Command;

use serde_json::json;

use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::events::wait::LONG;
use crate::support::home::Home;
use crate::support::lifecycle::{register, runtime_of};

const BROKEN: &str = "github.com/rabbytesoftware/e2e-broken";
const FIRST_LINE: &str = "line 1 of the installer";
const LAST_LINES: [&str; 2] = ["line 300 of the installer", "no compiler was found"];

fn printed_by_the_install(home: &Home) -> String {
    let asked = Command::new(home.self_binary())
        .args(["output", BROKEN, "--method", "install", "--tail", "1000"])
        .envs(home.env())
        .output()
        .expect("run quiver output");
    let said = String::from_utf8_lossy(&asked.stdout).into_owned();
    let errors = String::from_utf8_lossy(&asked.stderr);
    assert!(asked.status.success(), "quiver output: {errors}{said}");
    said
}

#[tokio::test]
async fn an_install_that_fails_shows_what_the_program_said_last() {
    let Some(env) = Env::load("failed_install") else {
        return;
    };
    let home = Home::fresh(&env, "failed_install");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let broken = register(&core, BROKEN).await;
    app.click(&format!("sidebar.row.{BROKEN}")).await;
    app.click("arrow.action.install").await;
    let step = core
        .until("the install to fail", LONG, || async {
            let last = runtime_of(&core, &broken).await["last_return"].clone();
            let mut steps = last["steps"].as_array().into_iter().flatten();
            steps.find(|step| step["status"] == "failed").cloned()
        })
        .await;
    let kept = step["output"].as_str().unwrap_or_default();
    for line in LAST_LINES {
        assert!(kept.contains(line), "{line:?} isn't in {step}");
    }
    assert!(!kept.contains(FIRST_LINE), "the step kept everything");

    let all = printed_by_the_install(&home);
    for line in [FIRST_LINE, LAST_LINES[0], LAST_LINES[1]] {
        assert!(all.contains(line), "{line:?} isn't in {all}");
    }

    app.node("arrow.notice").await;
    app.shot("the-install-failed").await;
    app.matching(json!({"id": "arrow.notice", "label_contains": LAST_LINES[1]}))
        .await;
}
