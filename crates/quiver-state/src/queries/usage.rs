use quiver_core_client::NewRoute;

use super::host::Host;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::Usage;
use crate::dto::usage::{to_usage, UsageDto};
use crate::namespace::namespace_segment;
use crate::{Error, Result};

pub async fn fetch_usage(
    api: &dyn CoreApi,
    host: &Host,
    namespace: &str,
) -> Result<Option<Usage>> {
    let path = format!("/v0/arrow/{}/usage", namespace_segment(namespace));
    match host.ask(NewRoute::Usage, api.get::<UsageDto>(&path)).await {
        Ok(dto) => Ok(Some(to_usage(dto))),
        Err(Error::OldCore) => Ok(None),
        Err(err) if err.is_not_found() => Ok(None),
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};

    const GAME: &str = "github.com/acme/game@stable";

    #[tokio::test]
    async fn the_size_is_what_the_host_measured() {
        let api = FakeCoreApi::with_examples().unwrap();
        let host = Host::new(Arc::new(api.clone()), Arc::default());
        assert_eq!(
            fetch_usage(&api, &host, GAME).await.unwrap(),
            Some(Usage {
                bytes: 412_345_678,
                files: 1204,
                measured_at: "2026-12-23T14:05:00Z".into(),
            })
        );
    }

    #[tokio::test]
    async fn a_host_that_cannot_measure_has_no_size_and_a_failure_stays_one() {
        let api = FakeCoreApi::new();
        let host = Host::new(Arc::new(api.clone()), Arc::default());
        assert_eq!(fetch_usage(&api, &host, "a").await.unwrap(), None);
        assert!(!host.supports(NewRoute::Usage));
        api.route_error(Method::Get, "/v0/arrow/a/usage", 500, "disk");
        assert!(fetch_usage(&api, &host, "a").await.is_err());
    }
}
