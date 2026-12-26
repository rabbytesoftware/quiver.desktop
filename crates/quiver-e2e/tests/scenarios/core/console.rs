use serde_json::{json, Value};

use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::events::wait::LONG;
use crate::support::home::Home;

const LINE: &str = "console.line.";
const LEVELS: [&str; 4] = ["debug", "info", "warn", "error"];
const EXEC: &str = "/v0/console/exec";
const LONGEST_LINE: usize = 1024;

async fn enter(
    app: &mut App,
    line: &str,
) {
    app.matching(json!({"id": "console.input", "state_contains": "[focused]"}))
        .await;
    app.bridge.type_text(None, line).await.expect("type");
    app.bridge.key("enter").await.expect("press enter");
}

async fn run(
    app: &mut App,
    line: &str,
) {
    enter(app, line).await;
    app.matching(json!({
        "prefix": LINE, "state_contains": "cmd", "label_contains": format!("RUN you {line}")
    }))
    .await;
}

async fn note(
    app: &mut App,
    text_part: &str,
) -> String {
    app.matching(
        json!({"prefix": LINE, "state_contains": "note:error", "label_contains": text_part}),
    )
    .await
    .label
}

fn audits(
    home: &Home,
    command: &str,
    code: i64,
) -> usize {
    let is_of_the_command = |record: &Value| {
        let ran = record["command"].as_str().unwrap_or_default();
        record["msg"] == "exec"
            && record["code"] == code
            && ran.trim_start_matches("quiver ") == command
    };
    let log = std::fs::read_to_string(home.daemon_log()).expect("the log of Core");
    let (written, _half_a_line) = log.rsplit_once('\n').unwrap_or_default();
    let records = written.lines().map(|line| {
        serde_json::from_str::<Value>(line).unwrap_or_else(|e| panic!("{e} in {line}"))
    });
    records.filter(is_of_the_command).count()
}

async fn audited(
    home: &Home,
    command: &str,
    code: i64,
    times: usize,
) {
    home.until(
        &format!("the daemon to audit `{command}` at code {code}, {times} times"),
        LONG,
        || async { (audits(home, command, code) >= times).then_some(()) },
    )
    .await;
}

async fn the_indicator_names_both_builds(
    app: &mut App,
    core: &Daemon,
) {
    let versions = core.get("/versions").await.expect("versions");
    assert_eq!(versions.status, 200);
    let versions = versions.json();
    let features = versions["features"].to_string();
    assert!(features.contains("console.v1"), "features: {features}");
    let build = app
        .matching(json!({"id": "sidebar.build", "state_contains": "core "}))
        .await;
    assert!(build.state.contains("app "), "indicator: {}", build.state);
    let version = versions["version"].as_str().expect("a version");
    let shown = version.replacen('-', " ", 1);
    assert!(
        build.state.contains(&shown),
        "indicator {:?} lacks the daemon's version {shown}",
        build.state
    );
    app.shot("console-indicator").await;
}

async fn the_indicator_opens_the_daemon_s_log(app: &mut App) {
    assert!(
        app.find("screen.console").await.is_none(),
        "the console is drawn while closed"
    );
    app.click("sidebar.build").await;
    app.node("screen.console").await;
    app.matching(json!({"prefix": LINE, "state_contains": "log:"}))
        .await;
    let rows = app.with_prefix(LINE).await;
    let levels: Vec<_> = rows
        .iter()
        .filter_map(|row| row.state.strip_prefix("log:"))
        .collect();
    assert!(!levels.is_empty());
    for level in levels {
        assert!(LEVELS.contains(&level), "level {level}");
    }
    app.shot("console-open").await;
}

async fn a_command_shows_what_it_said_and_a_clean_exit_adds_nothing(
    app: &mut App,
    home: &Home,
) {
    enter(app, "version").await;
    app.matching(
        json!({"prefix": LINE, "state_contains": "out:", "label_contains": "daemon stable"}),
    )
    .await;
    audited(home, "version", 0, 1).await;
    enter(app, "list").await;
    audited(home, "list", 0, 1).await;
    app.matching(
        json!({"prefix": LINE, "state_contains": "log:", "label_contains": "quiver list"}),
    )
    .await;
    app.matching(json!({"id": "console.output", "state_contains": " 0 running"}))
        .await;
    let rows = app.with_prefix(LINE).await;
    assert!(rows.iter().all(|row| row.state != "note:error"));
}

async fn a_refusal_is_in_the_daemon_s_words(app: &mut App) {
    for (line, command) in [
        ("daemon", "daemon"),
        ("add github.com/char2cs/crowbar", "add"),
    ] {
        run(app, line).await;
        let refused = note(app, &format!("command \"{command}\"")).await;
        assert_eq!(
            refused,
            format!("Refused (403): command \"{command}\" is not available in the console")
        );
    }
    app.shot("console-refused").await;
    run(app, "install \"github.com/char2cs/crowbar\"").await;
    let refused = note(app, "Refused (400)").await;
    assert!(
        refused.starts_with("Refused (400): line must be 1 to 1024 bytes"),
        "{refused}"
    );
    assert!(refused.ends_with("quoting is not supported"), "{refused}");
}

async fn another_server_is_never_asked(
    app: &mut App,
    home: &Home,
) {
    let before = audits(home, "version", 0);
    enter(app, "version --server tcp://127.0.0.1:1").await;
    audited(home, "version", 0, before + 1).await;
}

async fn a_command_never_waits_for_a_yes(
    app: &mut App,
    home: &Home,
) {
    enter(app, "arrow remove github.com/example/not-there").await;
    app.matching(json!({"prefix": LINE, "label_contains": "requires --yes"}))
        .await;
    note(app, "Exited with code 2").await;
    audited(home, "arrow remove", 2, 1).await;
}

async fn answers(
    core: &Daemon,
    line: &str,
    status: u16,
) {
    let body = json!({ "line": line });
    let reply = core.post(EXEC, Some(body)).await.expect("exec");
    let start: String = line.chars().take(40).collect();
    assert_eq!(reply.status, status, "{start}");
}

async fn the_daemon_keeps_to_its_own_rules(core: &Daemon) {
    for line in ["daemon", "self-update /tmp/x", "context list"] {
        answers(core, line, 403).await;
    }
    let too_long = "x".repeat(LONGEST_LINE + 1);
    for line in [
        "install \"a b\"",
        "install 'a'",
        "list; id",
        "list | cat",
        "install $(id)",
        "   ",
        &too_long,
    ] {
        answers(core, line, 400).await;
    }
}

fn name_of(command: &Value) -> String {
    let path = command["path"].as_array().expect("a path");
    let words: Vec<_> = path.iter().filter_map(Value::as_str).collect();
    words.join(" ")
}

async fn the_daemon_lists_what_it_runs(core: &Daemon) {
    let reply = core.get("/v0/console/commands").await.expect("commands");
    assert_eq!(reply.status, 200);
    let answer = reply.json();
    let commands = answer["commands"].as_array().expect("commands");
    let names: Vec<String> = commands.iter().map(name_of).collect();
    for (name, is_listed) in [
        ("install", true),
        ("arrow add", true),
        ("add", false),
        ("daemon", false),
    ] {
        let found = names.iter().any(|listed| listed == name);
        assert_eq!(found, is_listed, "{name} in {names:?}");
    }
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_build_indicator_and_the_daemon_console() {
    let env = Env::load("console");
    let home = Home::fresh(&env, "console");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());

    the_indicator_names_both_builds(&mut app, &core).await;
    the_indicator_opens_the_daemon_s_log(&mut app).await;
    a_command_shows_what_it_said_and_a_clean_exit_adds_nothing(&mut app, &home).await;
    a_refusal_is_in_the_daemon_s_words(&mut app).await;
    another_server_is_never_asked(&mut app, &home).await;
    a_command_never_waits_for_a_yes(&mut app, &home).await;
    the_daemon_keeps_to_its_own_rules(&core).await;
    the_daemon_lists_what_it_runs(&core).await;

    app.click("sidebar.build").await;
    app.gone("screen.console").await;
}
