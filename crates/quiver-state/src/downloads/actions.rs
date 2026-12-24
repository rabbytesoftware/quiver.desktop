use super::{drop_card, DownloadStore, DropTarget, JobButton};
use crate::domain::{DownloadJob, DownloadVerb};
use crate::namespace::selector_of;
use crate::queries::mutations::{Mutations, Variables};
use crate::queries::DownloadMutations;
use crate::Result;

#[derive(Clone)]
pub struct DownloadActions {
    store: DownloadStore,
    queue: DownloadMutations,
    arrows: Mutations,
}

impl DownloadActions {
    pub fn new(
        store: DownloadStore,
        queue: DownloadMutations,
        arrows: Mutations,
    ) -> Self {
        Self {
            store,
            queue,
            arrows,
        }
    }

    pub async fn press(
        &self,
        job_id: &str,
        button: JobButton,
    ) -> Result<()> {
        match button {
            JobButton::Pause => self.queue.pause(job_id).await,
            JobButton::Resume => self.queue.resume(job_id).await,
            JobButton::DownloadNow => self.queue.download_now(job_id).await,
            JobButton::Cancel => self.queue.cancel(job_id).await,
        }
    }

    pub async fn drop_card(
        &self,
        job_id: &str,
        target: &DropTarget,
    ) -> Result<()> {
        let host = self.queue.host().id();
        let jobs = self.store.of(&host).queue.jobs;
        let Some(moving) = drop_card(&jobs, job_id, target) else {
            return Ok(());
        };
        self.store.begin_move(&host, moving.clone());
        self.queue
            .move_to(job_id, moving.position)
            .await
            .inspect_err(|_| self.store.refuse_move(&host, &moving))
    }

    pub async fn clear_finished(&self) -> Result<()> {
        self.queue.clear_finished().await
    }

    pub fn close_failure(
        &self,
        job_id: &str,
    ) {
        self.store.close_failure(&self.queue.host().id(), job_id);
    }

    pub async fn try_again(
        &self,
        job: &DownloadJob,
        variables: &Variables,
    ) -> Result<()> {
        let namespace = &job.namespace;
        match job.verb {
            DownloadVerb::Install => self.arrows.install(namespace, variables).await,
            DownloadVerb::Update => self.arrows.update(namespace, variables).await.map(drop),
            DownloadVerb::Switch => {
                let selector = selector_of(job.switch_to.as_deref().unwrap_or_default());
                self.queue
                    .switch(namespace, selector, variables)
                    .await
                    .map(drop)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{json, Value};

    use super::*;
    use crate::core_api::fake_examples::DOWNLOAD_QUEUE;
    use crate::core_api::{ApiError, ApiResult, CoreApi, FakeCoreApi, Method};
    use crate::domain::LOCAL_CONNECTION_ID;
    use crate::downloads::PendingMove;
    use crate::dto::download::to_download_queue;
    use crate::queries::{Host, QueryClient};

    const CROWBAR: &str = "0d6b8a54-3f1e-4c7d-9b60-2ae5d7f4c913";
    const BLENDER: &str = "77af2c19-e05b-4d86-8f3a-61b9c4d20e7f";
    const MOVE_BLENDER: &str = "/v0/download/77af2c19-e05b-4d86-8f3a-61b9c4d20e7f/move";

    fn setup(api: &FakeCoreApi) -> (DownloadStore, DownloadActions) {
        let api: Arc<dyn CoreApi> = Arc::new(api.clone());
        let store = DownloadStore::default();
        let queue = serde_json::from_str(DOWNLOAD_QUEUE).unwrap();
        store.set_queue(LOCAL_CONNECTION_ID, to_download_queue(queue));
        let host = Host::new(api.clone(), Arc::default());
        let actions = DownloadActions::new(
            store.clone(),
            DownloadMutations::new(api.clone(), host),
            Mutations::new(api, QueryClient::new()),
        );
        (store, actions)
    }

    fn sent(api: &FakeCoreApi) -> Vec<(String, Option<Value>)> {
        api.calls()
            .into_iter()
            .map(|call| (format!("{} {}", call.method, call.path), call.body))
            .collect()
    }

    #[tokio::test]
    async fn each_button_sends_its_request() {
        let api = FakeCoreApi::with_examples().unwrap();
        let (_, actions) = setup(&api);
        for (job, button) in [
            (CROWBAR, JobButton::Pause),
            (CROWBAR, JobButton::Resume),
            (BLENDER, JobButton::DownloadNow),
            (BLENDER, JobButton::Cancel),
        ] {
            actions.press(job, button).await.unwrap();
        }
        actions.clear_finished().await.unwrap();
        assert_eq!(
            sent(&api),
            [
                (format!("POST /v0/download/{CROWBAR}/pause"), None),
                (format!("POST /v0/download/{CROWBAR}/resume"), None),
                (format!("POST {MOVE_BLENDER}"), Some(json!({"position": 0}))),
                (format!("DELETE /v0/download/{BLENDER}"), None),
                ("DELETE /v0/download".to_string(), None),
            ]
        );
    }

    #[tokio::test]
    async fn a_dropped_card_is_marked_before_the_answer_and_goes_back_when_refused() {
        let api = FakeCoreApi::new();
        let (store, actions) = setup(&api);
        let moving = PendingMove {
            job_id: BLENDER.into(),
            position: 0,
        };
        let seen = store.clone();
        let expected = moving.clone();
        api.route_fn(Method::Post, MOVE_BLENDER, move |_| {
            assert_eq!(
                seen.of(LOCAL_CONNECTION_ID).moving.as_ref(),
                Some(&expected)
            );
            async {
                Ok(ApiResult {
                    status: 200,
                    data: None,
                })
            }
        });
        actions.drop_card(BLENDER, &DropTarget::Now).await.unwrap();
        assert_eq!(store.of(LOCAL_CONNECTION_ID).moving, Some(moving));

        api.route_fn(Method::Post, MOVE_BLENDER, |_| async {
            Err(ApiError::new("its steps have started", 422))
        });
        let refused = actions.drop_card(BLENDER, &DropTarget::Now).await;
        assert_eq!(refused.unwrap_err().to_string(), "its steps have started");
        assert_eq!(store.of(LOCAL_CONNECTION_ID).moving, None);
    }

    #[tokio::test]
    async fn a_card_dropped_where_it_was_sends_nothing() {
        let api = FakeCoreApi::new();
        let (_, actions) = setup(&api);
        let target = DropTarget::After(CROWBAR.into());
        actions.drop_card(BLENDER, &target).await.unwrap();
        assert_eq!(sent(&api), []);
    }

    #[tokio::test]
    async fn trying_again_asks_for_the_same_thing() {
        let api = FakeCoreApi::new();
        for path in [
            "/v0/runtime/a/install",
            "/v0/runtime/a/update",
            "/v0/arrow/a/switch",
        ] {
            api.route_status(Method::Post, path, 202, None);
        }
        let (_, actions) = setup(&api);
        for verb in [
            DownloadVerb::Install,
            DownloadVerb::Update,
            DownloadVerb::Switch,
        ] {
            let job = DownloadJob {
                namespace: "a".into(),
                verb,
                switch_to: Some("a@nightly".into()),
                ..DownloadJob::default()
            };
            actions.try_again(&job, &Variables::new()).await.unwrap();
        }
        let variables = Some(json!({"variables": {}}));
        assert_eq!(
            sent(&api),
            [
                ("POST /v0/runtime/a/install".to_string(), variables.clone()),
                ("POST /v0/runtime/a/update".to_string(), variables),
                (
                    "POST /v0/arrow/a/switch".to_string(),
                    Some(json!({"selector": "nightly", "variables": {}}))
                ),
            ]
        );
    }
}
