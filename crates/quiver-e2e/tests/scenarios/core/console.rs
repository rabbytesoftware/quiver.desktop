use serde_json::json;

use crate::support::app::App;
use crate::support::daemon::Daemon;
use crate::support::env::Env;
use crate::support::events::wait::LONG;
use crate::support::home::Home;

const LINE: &str = "console.line.";

async fn run(
    app: &mut App,
    line: &str,
) {
    app.enter_text("console.input", line).await;
    app.matching(
        json!({"prefix": LINE, "state_contains": "cmd", "label_contains": format!("> {line}")}),
    )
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
    std::fs::read_to_string(home.daemon_log())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|r| {
            r["msg"] == "exec"
                && r["command"]
                    .as_str()
                    .is_some_and(|c| c.trim_start_matches("quiver ") == command)
                && r["code"] == code
        })
        .count()
}

async fn audited(
    home: &Home,
    command: &str,
    code: i64,
) {
    home.until(
        &format!("the daemon to audit `{command}` at code {code}"),
        LONG,
        || async { (audits(home, command, code) > 0).then_some(()) },
    )
    .await;
}

#[tokio::test]
#[ignore = "runs only in the E2E box"]
async fn the_build_indicator_and_the_daemon_console() {
    let env = Env::load("console");
    let home = Home::fresh(&env, "console");
    let mut app = App::launch(&env, &home).await;
    app.wait_ready().await;
    let core = Daemon::unix(home.socket());

    let versions = core.get("/versions").await.expect("versions");
    assert_eq!(versions.status, 200);
    let features = versions.json()["features"].clone();
    assert!(
        features.to_string().contains("console.v1"),
        "features: {features}"
    );

    let build = app
        .matching(json!({"id": "sidebar.build", "state_contains": "core "}))
        .await;
    assert!(build.state.contains("app "), "indicator: {}", build.state);
    if let Some(version) = versions.json()["version"].as_str() {
        let shown = version.replacen('-', " ", 1);
        assert!(
            build.state.contains(&shown),
            "indicator {:?} lacks the daemon's version {shown}",
            build.state
        );
    }
    app.shot("console-indicator").await;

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
        .filter_map(|n| n.state.strip_prefix("log:"))
        .collect();
    assert!(!levels.is_empty());
    for level in levels.iter().take(20) {
        assert!(
            ["debug", "info", "warn", "error"].contains(level),
            "level {level}"
        );
    }
    app.shot("console-open").await;

    run(&mut app, "version").await;
    app.matching(
        json!({"prefix": LINE, "state_contains": "out:", "label_contains": "daemon stable"}),
    )
    .await;

    run(&mut app, "list").await;
    audited(&home, "list", 0).await;
    app.matching(
        json!({"prefix": LINE, "state_contains": "log:", "label_contains": "quiver list"}),
    )
    .await;
    assert!(
        app.with_prefix(LINE)
            .await
            .iter()
            .all(|n| n.state != "note:error"),
        "a clean exit must say nothing extra"
    );

    run(&mut app, "daemon").await;
    let refused = note(&mut app, "Refused (403)").await;
    assert_eq!(
        refused,
        "Refused (403): command \"daemon\" is not available in the console"
    );
    run(&mut app, "add github.com/char2cs/crowbar").await;
    let refused = note(&mut app, "command \"add\"").await;
    assert_eq!(
        refused,
        "Refused (403): command \"add\" is not available in the console"
    );
    app.shot("console-refused").await;

    run(&mut app, "install \"github.com/char2cs/crowbar\"").await;
    let refused = note(&mut app, "Refused (400)").await;
    assert!(
        refused.starts_with("Refused (400): line must be 1 to 1024 bytes")
            && refused.ends_with("quoting is not supported"),
        "{refused}"
    );

    let before = audits(&home, "version", 0);
    run(&mut app, "version --server tcp://127.0.0.1:1").await;
    home.until(
        "the daemon to audit the --server run of `version` at code 0",
        LONG,
        || async { (audits(&home, "version", 0) == before + 1).then_some(()) },
    )
    .await;

    run(&mut app, "arrow remove github.com/example/not-there").await;
    app.matching(json!({"prefix": LINE, "label_contains": "requires --yes"}))
        .await;
    note(&mut app, "Exited with code 2").await;

    audited(&home, "version", 0).await;
    audited(&home, "arrow remove", 2).await;

    for line in ["daemon", "self-update /tmp/x", "context list"] {
        let r = core
            .post("/v0/console/exec", Some(json!({ "line": line })))
            .await
            .expect("exec");
        assert_eq!(r.status, 403, "{line}");
    }
    let too_long = "x".repeat(1025);
    for line in [
        "install \"a b\"",
        "install 'a'",
        "list; id",
        "list | cat",
        "install $(id)",
        "   ",
        too_long.as_str(),
    ] {
        let r = core
            .post("/v0/console/exec", Some(json!({ "line": line })))
            .await
            .expect("exec");
        assert_eq!(r.status, 400, "{}", &line[..line.len().min(40)]);
    }

    let commands = core.get("/v0/console/commands").await.expect("commands");
    assert_eq!(commands.status, 200);
    let names: Vec<String> = commands.json()["commands"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|c| {
                    c["path"]
                        .as_array()
                        .map(|p| {
                            p.iter()
                                .filter_map(|s| s.as_str())
                                .collect::<Vec<_>>()
                                .join(" ")
                        })
                        .unwrap_or_default()
                })
                .collect()
        })
        .unwrap_or_default();
    assert!(
        names.contains(&"install".to_string()) && names.contains(&"arrow add".to_string()),
        "{names:?}"
    );
    assert!(
        !names.contains(&"add".to_string()) && !names.contains(&"daemon".to_string()),
        "{names:?}"
    );

    app.click("sidebar.build").await;
    app.gone("screen.console").await;
}
