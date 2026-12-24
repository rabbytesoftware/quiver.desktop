use quiver_core_client::NewRoute;

use crate::arrow_details::removal::{offered_removal, Removal};
use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::DownloadJob;
use crate::dto::download::{to_download_queue, DownloadQueueDto};
use crate::queries::arrow::fetch_arrow_detail;
use crate::queries::download_mutations::DOWNLOADS_PATH;
use crate::queries::Host;
use crate::{Error, Result};

async fn job_of(
    api: &dyn CoreApi,
    host: &Host,
    namespace: &str,
) -> Result<Option<DownloadJob>> {
    let read = api.get::<DownloadQueueDto>(DOWNLOADS_PATH);
    match host.ask(NewRoute::Downloads, read).await {
        Ok(queue) => Ok(to_download_queue(queue)
            .jobs
            .into_iter()
            .find(|job| job.stage.is_active() && job.concerns(namespace))),
        Err(_) if !host.supports(NewRoute::Downloads) => Ok(None),
        Err(err) => Err(err),
    }
}

pub(super) async fn check_it_can_leave(
    api: &dyn CoreApi,
    host: &Host,
    namespace: &str,
) -> Result<()> {
    let job = job_of(api, host, namespace).await?;
    let detail = fetch_arrow_detail(api, namespace).await?;
    match offered_removal(&detail, job.as_ref()) {
        Some(Removal::RemoveFromLibrary) => Ok(()),
        Some(Removal::Uninstall) | None => Err(Error::StillInstalled),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};

    const GAME: &str = "github.com/acme/game@stable";
    const PATH: &str = "/v0/arrow/github.com%2Facme%2Fgame%40stable";
    const BROKEN: u16 = 500;

    fn core_with(state: &str) -> FakeCoreApi {
        let core = FakeCoreApi::new();
        let detail = json!({
            "namespace": GAME, "name": "Game", "description": "", "tags": null,
            "state": state, "user_installed": true
        });
        core.route(Method::Get, PATH, detail);
        let manifest = json!({
            "namespace": "github.com/acme/game", "name": "Game", "tags": null,
            "variables": [], "targets": {}
        });
        core.route(Method::Get, &format!("{PATH}/manifest"), manifest);
        core
    }

    async fn asked(core: &FakeCoreApi) -> Result<()> {
        let host = Host::new(Arc::new(core.clone()), Arc::default());
        check_it_can_leave(core, &host, GAME).await
    }

    #[tokio::test]
    async fn only_what_is_not_installed_and_waits_for_nothing_can_leave() {
        for (state, stage, answer) in [
            ("absent", "done", Ok(())),
            ("absent", "queued", Err(Error::StillInstalled)),
            ("absent", "downloading", Err(Error::StillInstalled)),
            ("ready", "done", Err(Error::StillInstalled)),
            ("installing", "done", Err(Error::StillInstalled)),
        ] {
            let core = core_with(state);
            let job = json!({
                "id": "j", "namespace": GAME, "verb": "install", "stage": stage, "position": null
            });
            core.answer_downloads(&json!({"paused": false, "jobs": [job]}));
            assert_eq!(asked(&core).await, answer, "{state}, {stage}");
        }
    }

    #[tokio::test]
    async fn a_core_without_a_queue_has_no_job_for_it() {
        assert_eq!(asked(&core_with("absent")).await, Ok(()));
    }

    #[tokio::test]
    async fn nothing_leaves_while_its_state_or_the_queue_cannot_be_read() {
        for path in [PATH, DOWNLOADS_PATH] {
            let core = core_with("absent");
            core.answer_downloads(&json!({"paused": false, "jobs": []}));
            core.route_error(Method::Get, path, BROKEN, "no");
            assert!(matches!(asked(&core).await, Err(Error::Api(_))), "{path}");
        }
    }
}
