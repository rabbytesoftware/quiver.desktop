use crate::arrow_details::removal::{offered_removals, Removal};
use crate::core_api::CoreApi;
use crate::domain::ArrowDetail;
use crate::queries::arrow::fetch_arrow_detail;
use crate::{Error, Result};

fn has_left(detail: &ArrowDetail) -> bool {
    detail.state.is_nowhere() && !detail.user_installed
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

pub(super) fn check_it_can_leave(detail: &ArrowDetail) -> Result<()> {
    match offered_removals(detail, None).contains(&Removal::RemoveFromLibrary) {
        true => Ok(()),
        false => Err(Error::StillInstalled),
    }
}

#[cfg(test)]
mod tests {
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
        let detail = still_there(core, GAME).await?.unwrap();
        check_it_can_leave(&detail)
    }

    #[tokio::test]
    async fn only_what_is_not_installed_can_leave() {
        for (state, answer) in [
            ("absent", Ok(())),
            ("ready", Err(Error::StillInstalled)),
            ("installing", Err(Error::StillInstalled)),
        ] {
            assert_eq!(asked(&core_with(state)).await, answer, "{state}");
        }
    }

    #[tokio::test]
    async fn nothing_leaves_while_its_state_cannot_be_read() {
        let core = core_with("absent");
        core.route_error(Method::Get, PATH, BROKEN, "no");
        assert!(matches!(asked(&core).await, Err(Error::Api(_))));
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
