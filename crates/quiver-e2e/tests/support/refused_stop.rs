use serde_json::Value;

use super::daemon::Daemon;
use super::events::wait::LONG;
use super::lifecycle::runtime_of;

fn reason_of(last: &Value) -> Option<String> {
    if last["method"] != "_stop" || last["outcome"] != "failed" {
        return None;
    }
    let mut steps = last["steps"].as_array()?.iter();
    let failed = steps.find(|step| step["status"] == "failed")?;
    let reason = failed["error"].as_str();
    reason.filter(|told| !told.is_empty()).map(String::from)
}

pub async fn refused_stop(
    core: &Daemon,
    identity: &str,
) -> String {
    core.until("the stop to be refused", LONG, || async {
        reason_of(&runtime_of(core, identity).await["last_return"])
    })
    .await
}
