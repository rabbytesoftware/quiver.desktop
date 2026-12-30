use std::sync::Arc;

use quiver_core_client::malformed;
use serde_json::Value;
use tokio::sync::Notify;

use super::now::Now;
use crate::domain::{LastReturn, Outcome, RuntimeUpdate};
use crate::downloads::DownloadStore;
use crate::dto::runtime::{to_runtime_update, RuntimeUpdateDto};
use crate::queries::runtimes::RUNTIME_ENDPOINT;
use crate::store::ArrowStore;
use crate::transport::ws_manager::{is_reconnect_sentinel, Subscription, WsManager};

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

pub(super) struct RuntimeStream {
    pub(super) arrows: ArrowStore,
    pub(super) downloads: DownloadStore,
    pub(super) host: String,
    pub(super) now: Now,
    pub(super) reconnected: Arc<Notify>,
}

impl RuntimeStream {
    fn on_frame(
        &self,
        data: &Value,
    ) {
        if is_reconnect_sentinel(data) {
            self.reconnected.notify_one();
            return;
        }
        let Some(update) = read_update(data) else {
            return;
        };
        self.downloads.hear(&self.host, &update, (self.now)());
        self.show(update);
    }

    fn show(
        &self,
        update: RuntimeUpdate,
    ) {
        let entry = self.arrows.entry(&update.namespace);
        let was_running = entry.is_some_and(|entry| entry.active_run.is_some());
        let ended = was_running && update.active_run.is_none();
        let finished_update = ended && is_successful_update(update.last_return.as_ref());
        self.arrows.apply_runtime_update(update);
        if finished_update {
            self.arrows.refresh_catalog();
        }
    }

    pub(super) fn open(
        self,
        ws: &WsManager,
    ) -> Subscription {
        ws.subscribe(RUNTIME_ENDPOINT, move |data| self.on_frame(data))
    }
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
