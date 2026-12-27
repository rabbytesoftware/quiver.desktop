use async_trait::async_trait;

use super::PlatformSource;
use crate::core_api::PinnedApi;
use crate::queries::Host;

pub struct HostPlatform(pub Host);

#[async_trait]
impl PlatformSource for HostPlatform {
    async fn platform_of(
        &self,
        pinned: &PinnedApi,
    ) -> Option<String> {
        let host = &pinned.host;
        let told = self.0.platform_told_by(host, pinned.api.as_ref()).await;
        if let Err(err) = &told {
            let reason = err.without_what_core_said();
            log::info!("the search fits no platform, {host} said none: {reason}");
        }
        told.ok()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;
    use crate::core_api::{CoreApi, FakeCoreApi, Method};
    use crate::domain::{local_connection, ConnectionConfig, ConnectionKind, LOCAL_CONNECTION_ID};

    const PLATFORM: &str = "/v0/system/platform";
    const LAB: &str = "lab";

    fn source(api: &FakeCoreApi) -> HostPlatform {
        HostPlatform(Host::new(Arc::new(api.clone()), Arc::default()))
    }

    async fn asked(
        source: &HostPlatform,
        api: &FakeCoreApi,
    ) -> Option<String> {
        source.platform_of(&api.pin().await).await
    }

    #[tokio::test]
    async fn the_platform_is_the_one_of_the_host_that_is_searched() {
        let api = FakeCoreApi::new();
        let source = source(&api);
        for (host, platform) in [(LOCAL_CONNECTION_ID, "darwin/arm64"), (LAB, "linux/amd64")] {
            api.set_active_host(host);
            api.route(Method::Get, PLATFORM, json!({ "platform": platform }));
            assert_eq!(asked(&source, &api).await.as_deref(), Some(platform));
        }
    }

    #[tokio::test]
    async fn a_host_that_said_its_platform_is_not_asked_again() {
        let api = FakeCoreApi::new();
        api.set_active_host(LAB);
        api.route(Method::Get, PLATFORM, json!({"platform": "linux/arm64"}));
        let source = source(&api);
        source.0.connect(LAB);
        let lab = ConnectionConfig {
            id: LAB.into(),
            kind: ConnectionKind::Remote,
            ..local_connection()
        };
        source.0.read_platform(&lab, "darwin/arm64").await;
        assert_eq!(asked(&source, &api).await.as_deref(), Some("linux/arm64"));
        assert_eq!(api.calls_to(Method::Get, PLATFORM), 1);
    }

    #[tokio::test]
    async fn a_host_without_an_answer_fits_everything_until_it_gives_one() {
        let api = FakeCoreApi::new();
        api.set_active_host(LAB);
        api.route_error(Method::Get, PLATFORM, 502, "no answer");
        let source = source(&api);
        assert_eq!(asked(&source, &api).await, None);
        api.route(Method::Get, PLATFORM, json!({"platform": "linux/arm64"}));
        assert_eq!(asked(&source, &api).await.as_deref(), Some("linux/arm64"));
    }
}
