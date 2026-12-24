mod waiting_patch;

use std::sync::Arc;

use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};

use self::waiting_patch::WaitingPatch;
use super::engine::{ConfigView, PatchResult};
use super::engine_io::patch_and_reload;
use crate::core_api::CoreApi;
use crate::queries::Host;
use crate::transport::api::RawFetch;

pub struct ConfigPatches {
    waiting: mpsc::UnboundedSender<WaitingPatch>,
}

impl ConfigPatches {
    pub fn to_host(
        host: Host,
        raw: Arc<dyn RawFetch>,
        api: Arc<dyn CoreApi>,
        runtime: &Handle,
    ) -> Self {
        let (waiting, next) = mpsc::unbounded_channel();
        runtime.spawn(send_in_order(next, host, raw, api));
        Self { waiting }
    }

    pub async fn answer_to(
        asked: oneshot::Receiver<Result<(PatchResult, ConfigView), String>>
    ) -> Result<(PatchResult, ConfigView), String> {
        asked.await.unwrap_or_else(|error| Err(error.to_string()))
    }

    pub fn send(
        &self,
        patch: Value,
    ) -> oneshot::Receiver<Result<(PatchResult, ConfigView), String>> {
        let (answer, asked) = oneshot::channel();
        if self.waiting.send(WaitingPatch { patch, answer }).is_err() {
            log::error!("settings: nobody sends the changes any more");
        }
        asked
    }
}

async fn send_in_order(
    mut next: mpsc::UnboundedReceiver<WaitingPatch>,
    host: Host,
    raw: Arc<dyn RawFetch>,
    api: Arc<dyn CoreApi>,
) {
    let meant_for = host.id();
    while let Some(WaitingPatch { patch, answer }) = next.recv().await {
        if host.id() != meant_for {
            log::info!("settings: a change for {meant_for} is dropped, another host is in use");
            continue;
        }
        let answered = patch_and_reload(raw.as_ref(), api.as_ref(), &patch).await;
        if let Err(Err(error)) = answer.send(answered) {
            log::warn!("settings: a change failed after its page was left: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::core_api::{ApiError, FakeCoreApi, Method};
    use crate::transport::api::RawResponse;

    const CONFIG: &str = "/v0/config";

    struct HeldAnswers {
        asked: mpsc::UnboundedSender<(Value, oneshot::Sender<()>)>,
    }

    #[async_trait::async_trait]
    impl RawFetch for HeldAnswers {
        async fn fetch(
            &self,
            _: Method,
            _: &str,
            body: Option<String>,
        ) -> Result<RawResponse, ApiError> {
            let (go_on, held) = oneshot::channel();
            let patch = serde_json::from_str(&body.unwrap()).unwrap();
            self.asked.send((patch, go_on)).unwrap();
            held.await.unwrap();
            Ok(RawResponse {
                status: 200,
                status_text: String::new(),
                proxy_error: false,
                body: json!({"data": {"applied": ["a"], "rejected": []}}).to_string(),
            })
        }
    }

    type Asked = mpsc::UnboundedReceiver<(Value, oneshot::Sender<()>)>;

    fn patches() -> (ConfigPatches, Host, Asked) {
        let api = FakeCoreApi::new();
        let config = json!({"running": {}, "configured": {}, "defaults": {}});
        api.route(Method::Get, CONFIG, config);
        let api: Arc<dyn CoreApi> = Arc::new(api);
        let host = Host::new(api.clone(), Arc::default());
        let (asked, asks) = mpsc::unbounded_channel();
        let raw = Arc::new(HeldAnswers { asked });
        let patches = ConfigPatches::to_host(host.clone(), raw, api, &Handle::current());
        (patches, host, asks)
    }

    #[tokio::test]
    async fn a_patch_is_sent_only_after_the_one_before_was_answered() {
        let (patches, _, mut asks) = patches();
        let first = patches.send(json!(1));
        let second = patches.send(json!(2));
        let (patch, go_on) = asks.recv().await.unwrap();
        assert_eq!((patch, asks.is_empty()), (json!(1), true));
        go_on.send(()).unwrap();
        assert!(ConfigPatches::answer_to(first).await.is_ok());
        let (patch, go_on) = asks.recv().await.unwrap();
        assert_eq!(patch, json!(2));
        go_on.send(()).unwrap();
        assert!(ConfigPatches::answer_to(second).await.is_ok());
    }

    #[tokio::test]
    async fn what_was_sent_before_the_page_closed_still_goes_out() {
        let (patches, _, mut asks) = patches();
        for patch in [json!(1), json!(2)] {
            drop(patches.send(patch));
        }
        drop(patches);
        let mut sent = Vec::new();
        while let Some((patch, go_on)) = asks.recv().await {
            sent.push(patch);
            go_on.send(()).unwrap();
        }
        assert_eq!(sent, [json!(1), json!(2)]);
    }

    #[tokio::test]
    async fn a_patch_is_never_sent_to_another_host() {
        let (patches, host, mut asks) = patches();
        let first = patches.send(json!(1));
        let second = patches.send(json!(2));
        let (_, go_on) = asks.recv().await.unwrap();
        host.enter("lab");
        go_on.send(()).unwrap();
        assert!(ConfigPatches::answer_to(first).await.is_ok());
        assert!(ConfigPatches::answer_to(second).await.is_err());
        drop(patches);
        assert!(asks.recv().await.is_none());
    }
}
