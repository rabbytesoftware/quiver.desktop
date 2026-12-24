use quiver_core_client::NewRoute;

use crate::arrow_details::removal::{offered_removals, Removal};
use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::{ArrowDetail, ArrowState, DownloadJob};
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

fn has_left(detail: &ArrowDetail) -> bool {
    let is_nowhere = matches!(detail.state, ArrowState::Absent | ArrowState::Removed);
    is_nowhere && !detail.user_installed
}

pub(super) async fn still_there(
    api: &dyn CoreApi,
    namespace: &str,
) -> Result<Option<ArrowDetail>> {
    match fetch_arrow_detail(api, namespace).await {
        Ok(detail) => Ok(Some(detail).filter(|detail| !has_left(detail))),
        Err(err) if err.is_not_found() => Ok(None),
        Err(err) => Err(err),
    }
}

pub(super) async fn check_it_can_leave(
    api: &dyn CoreApi,
    host: &Host,
    detail: &ArrowDetail,
) -> Result<()> {
    let job = job_of(api, host, &detail.namespace).await?;
    match offered_removals(detail, job.as_ref()).contains(&Removal::RemoveFromLibrary) {
        true => Ok(()),
        false => Err(Error::StillInstalled),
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
        let detail = still_there(core, GAME).await?.unwrap();
        check_it_can_leave(core, &host, &detail).await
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

    #[tokio::test]
    async fn an_arrow_outside_the_library_is_there_only_while_it_is_installed() {
        for (state, user_installed, is_there) in [
            ("absent", true, true),
            ("absent", false, false),
            ("ready", false, true),
            ("installing", false, true),
        ] {
            let core = core_with(state);
            let detail = json!({
                "namespace": GAME, "name": "Game", "state": state, "user_installed": user_installed
            });
            core.route(Method::Get, PATH, detail);
            let found = still_there(&core, GAME).await.unwrap();
            assert_eq!(found.is_some(), is_there, "{state} {user_installed}");
        }
        let core = core_with("absent");
        core.route_error(Method::Get, PATH, 404, "no such arrow");
        assert_eq!(still_there(&core, GAME).await, Ok(None));
    }
}
