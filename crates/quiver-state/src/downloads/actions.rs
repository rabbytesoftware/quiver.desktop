use super::{drop_card, DownloadStore, DropTarget, JobButton};
use crate::queries::DownloadMutations;
use crate::Result;

#[derive(Clone)]
pub struct DownloadActions {
    pub store: DownloadStore,
    pub downloads: DownloadMutations,
    pub host: String,
}

impl DownloadActions {
    pub async fn press(
        &self,
        row: &str,
        button: JobButton,
    ) -> Result<()> {
        match button {
            JobButton::Pause => self.downloads.pause(row).await,
            JobButton::Resume => self.downloads.resume(row).await,
            JobButton::DownloadNow => self.downloads.download_now(row).await,
            JobButton::Cancel => self.downloads.cancel(row).await,
        }
    }

    pub async fn drop_card(
        &self,
        row: &str,
        target: &DropTarget,
    ) -> Result<()> {
        let jobs = self.store.of(&self.host).jobs;
        let Some(moving) = drop_card(&jobs, row, target) else {
            return Ok(());
        };
        self.store.begin_move(&self.host, moving.clone());
        let answer = self.downloads.move_to(row, moving.position).await;
        match &answer {
            Ok(()) => self.store.accept_move(&self.host, &moving),
            Err(_) => self.store.end_move(&self.host, &moving),
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{json, Value};

    use super::*;
    use crate::core_api::{ApiError, ApiResult, FakeCoreApi, Method};
    use crate::domain::{DownloadJob, LOCAL_CONNECTION_ID};
    use crate::downloads::PendingMove;

    const CROWBAR: &str = "github.com/char2cs/crowbar@stable";
    const BLENDER: &str = "github.com/acme/blender@stable";
    const CROWBAR_DOWNLOAD: &str = "/v0/runtime/github.com%2Fchar2cs%2Fcrowbar%40stable/download";
    const BLENDER_DOWNLOAD: &str = "/v0/runtime/github.com%2Facme%2Fblender%40stable/download";

    fn setup(api: &FakeCoreApi) -> (DownloadStore, DownloadActions) {
        let store = DownloadStore::default();
        let jobs = (0..)
            .zip([CROWBAR, BLENDER])
            .map(|(place, row)| DownloadJob {
                id: row.into(),
                namespace: row.into(),
                position: Some(place),
                ..DownloadJob::default()
            });
        store.show(LOCAL_CONNECTION_ID, jobs.collect());
        let actions = DownloadActions {
            store: store.clone(),
            downloads: DownloadMutations::new(Arc::new(api.clone())),
            host: LOCAL_CONNECTION_ID.into(),
        };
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
        let api = FakeCoreApi::new();
        for path in [CROWBAR_DOWNLOAD, BLENDER_DOWNLOAD] {
            for method in [Method::Patch, Method::Delete] {
                api.route_status(method, path, 204, None);
            }
        }
        let (_, actions) = setup(&api);
        for (row, button) in [
            (CROWBAR, JobButton::Pause),
            (CROWBAR, JobButton::Resume),
            (BLENDER, JobButton::DownloadNow),
            (BLENDER, JobButton::Cancel),
        ] {
            actions.press(row, button).await.unwrap();
        }
        let (crowbar, blender) = (
            format!("PATCH {CROWBAR_DOWNLOAD}"),
            format!("PATCH {BLENDER_DOWNLOAD}"),
        );
        assert_eq!(
            sent(&api),
            [
                (crowbar.clone(), Some(json!({"paused": true}))),
                (crowbar, Some(json!({"paused": false}))),
                (blender, Some(json!({"place": 0}))),
                (format!("DELETE {BLENDER_DOWNLOAD}"), None),
            ]
        );
    }

    #[tokio::test]
    async fn a_dropped_card_is_marked_before_the_answer_and_goes_back_when_refused() {
        let api = FakeCoreApi::new();
        let (store, actions) = setup(&api);
        let moving = |is_accepted| PendingMove {
            job_id: BLENDER.into(),
            position: 0,
            is_accepted,
        };
        let (seen, expected) = (store.clone(), moving(false));
        api.route_fn(Method::Patch, BLENDER_DOWNLOAD, move |_| {
            let shown = seen.of(LOCAL_CONNECTION_ID).moving;
            assert_eq!(shown.as_ref(), Some(&expected));
            let (status, data) = (204, None);
            std::future::ready(Ok(ApiResult { status, data }))
        });
        actions.drop_card(BLENDER, &DropTarget::Now).await.unwrap();
        assert_eq!(store.of(LOCAL_CONNECTION_ID).moving, Some(moving(true)));

        api.route_fn(Method::Patch, BLENDER_DOWNLOAD, |_| async {
            Err(ApiError::new("it downloads nothing", 404))
        });
        let refused = actions.drop_card(BLENDER, &DropTarget::Now).await;
        assert_eq!(refused.unwrap_err().to_string(), "it downloads nothing");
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
}
