mod run;
mod setup;

use std::process::Command;

use serde_json::json;

use crate::support::app::App;
use crate::support::home::Home;
use crate::support::procs::pgrep;

pub use run::Run;
pub use setup::Setup;

pub const NOT_CHECKED: &str = "Unknown";
pub const UP_TO_DATE: &str = "Up to date";

pub fn daemons() -> Vec<u32> {
    pgrep(&["-f", "quiver[^ ]* daemon"])
}

pub fn sha256(file: &std::path::Path) -> String {
    let out = Command::new("sha256sum")
        .arg(file)
        .output()
        .expect("sha256sum");
    String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

pub fn leftovers(home: &Home) -> Vec<String> {
    std::fs::read_dir(home.self_binary().parent().expect("self dir"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("quiver.old-"))
        .collect()
}

pub async fn value(
    app: &mut App,
    id: &str,
    text: &str,
) {
    app.matching(json!({"id": format!("settings.core.{id}.value"), "label_contains": text}))
        .await;
}

pub async fn open_engine(app: &mut App) {
    app.click("sidebar.settings").await;
    app.click("settings.tab.engine").await;
    app.node("settings.core.actions.row").await;
}
