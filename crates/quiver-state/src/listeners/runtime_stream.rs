use quiver_core_client::malformed;
use serde_json::Value;

use crate::domain::{LastReturn, Outcome, RuntimeUpdate};
use crate::dto::runtime::{to_runtime_update, RuntimeUpdateDto};
use crate::store::ArrowStore;
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};

const RUNTIME_ENDPOINT: &str = "/v0/runtime";
const UPDATE: &str = "update";

fn is_successful_update(last_return: Option<&LastReturn>) -> bool {
    last_return.is_some_and(|last| last.outcome == Outcome::Success && last.method_name() == UPDATE)
}

fn read_update(data: &Value) -> Option<RuntimeUpdate> {
    serde_json::from_value::<RuntimeUpdateDto>(data.clone())
        .inspect_err(|err| {
            let place = malformed(err);
            log::warn!("core-store: ignoring a malformed runtime frame: {place}");
        })
        .ok()
        .map(to_runtime_update)
}

fn on_runtime_frame(
    arrows: &ArrowStore,
    data: &Value,
) {
    if is_reconnect_sentinel(data) {
        return;
    }
    let Some(update) = read_update(data) else {
        return;
    };
    let was_running = arrows
        .entry(&update.namespace)
        .is_some_and(|entry| entry.active_run.is_some());
    let ended = was_running && update.active_run.is_none();
    let finished_update = ended && is_successful_update(update.last_return.as_ref());
    arrows.apply_runtime_update(update);
    if finished_update {
        arrows.refresh_catalog();
    }
}

pub(super) fn open_runtime(
    ws: &WsManager,
    arrows: &ArrowStore,
) -> Subscription {
    let arrows = arrows.clone();
    ws.subscribe(RUNTIME_ENDPOINT, move |data| {
        on_runtime_frame(&arrows, data)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last(
        method: &str,
        outcome: Outcome,
    ) -> Option<LastReturn> {
        Some(LastReturn {
            method: method.into(),
            outcome,
            ..LastReturn::default()
        })
    }

    #[test]
    fn only_a_successful_update_outcome_counts() {
        let counts = [
            last("update", Outcome::Success),
            last("_update", Outcome::Success),
            last("update", Outcome::Failed),
            last("update", Outcome::Unknown),
            last("install", Outcome::Success),
            None,
        ]
        .map(|last| is_successful_update(last.as_ref()));
        assert_eq!(counts, [true, true, false, false, false, false]);
    }
}
