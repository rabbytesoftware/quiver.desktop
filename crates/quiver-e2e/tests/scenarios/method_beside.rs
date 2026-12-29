use serde_json::{json, Value};
use tokio::process::Command;

use crate::support::app::App;
use crate::support::arrows::wait_arrow;
use crate::support::daemon::{enc, Daemon};
use crate::support::desktop::native_menu::{choose, opened};
use crate::support::env::Env;
use crate::support::events::wait::{within, LONG, SHORT};
use crate::support::home::Home;
use crate::support::lifecycle::{install, runtime_of};

const METHODS: &str = "github.com/rabbytesoftware/e2e-methods";
const REPORT: &str = "report";
const REFUSED: u16 = 422;

async fn wait_beside_run(
    core: &Daemon,
    identity: &str,
    what: &str,
    holds: impl Fn(&Value) -> bool,
) {
    core.until(what, LONG, || async {
        let runtime = runtime_of(core, identity).await;
        assert_eq!(runtime["state"], "running", "{runtime}");
        holds(&runtime["beside_run"]).then_some(())
    })
    .await;
}

async fn answer(
    home: &Home,
    text: &str,
) {
    let pipe = find_pipe(&home.quiver()).expect("the pipe of the arrow");
    let mut writer = Command::new("sh");
    writer.args(["-c", "echo \"$1\" >\"$2\"", "answer", text]);
    let written = writer.arg(pipe).kill_on_drop(true).status();
    let written = within("the method to take its answer", SHORT, written).await;
    assert!(written.expect("run sh").success());
}

fn find_pipe(folder: &std::path::Path) -> Option<std::path::PathBuf> {
    use std::os::unix::fs::FileTypeExt;

    let entries = std::fs::read_dir(folder).ok()?.flatten();
    let paths: Vec<_> = entries.map(|entry| entry.path()).collect();
    let is_pipe = |path: &std::path::PathBuf| {
        path.symlink_metadata()
            .is_ok_and(|kind| kind.file_type().is_fifo())
    };
    let here = paths.iter().find(|path| is_pipe(path)).cloned();
    here.or_else(|| paths.iter().find_map(|path| find_pipe(path)))
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn a_method_runs_beside_its_arrow_and_a_second_one_is_refused() {
    let env = Env::load("method_beside");
    let home = Home::fresh(&env, "method_beside");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());
    let arrow = install(&core, METHODS).await;
    app.click(&format!("sidebar.row.{METHODS}")).await;
    app.click("arrow.action.start").await;
    app.node("arrow.action.stop").await;

    app.click("arrow.more").await;
    let items = opened(&mut app, 1).await;
    choose(&mut app, &items, "backup", 1).await;
    wait_beside_run(&core, &arrow, "the method to run", |run| !run.is_null()).await;
    app.matching(json!({"id": "arrow.progress", "state_contains": "Wait for the answer"}))
        .await;
    app.node("arrow.action.stop").await;
    app.gone("arrow.more").await;
    app.shot("backup-beside").await;

    let second = core
        .post(&format!("/v0/runtime/{}/{REPORT}", enc(&arrow)), None)
        .await
        .expect("ask for a second method");
    assert_eq!(second.status, REFUSED, "{}", second.body);
    assert!(second.body.contains("state_violation"), "{}", second.body);

    answer(&home, "done").await;
    wait_beside_run(&core, &arrow, "the method to end", Value::is_null).await;
    app.gone("arrow.progress").await;
    app.click("arrow.action.stop").await;
    wait_arrow(&core, &arrow, "stopped", |arrow| arrow.state == "ready").await;
}
