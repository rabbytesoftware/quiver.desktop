use std::sync::Arc;

use async_trait::async_trait;
use tokio::sync::Mutex;

use super::PlatformSource;
use crate::core_api::CoreApi;
use crate::queries::Host;

type ToldBy = (String, Option<String>);

pub struct HostPlatform {
    host: Host,
    api: Arc<dyn CoreApi>,
    asked: Mutex<Option<ToldBy>>,
}

impl HostPlatform {
    pub fn new(
        host: Host,
        api: Arc<dyn CoreApi>,
    ) -> Self {
        Self {
            host,
            api,
            asked: Mutex::default(),
        }
    }
}

#[async_trait]
impl PlatformSource for HostPlatform {
    async fn platform(&self) -> Option<String> {
        let pinned = self.api.pin().await;
        if let Some(known) = self.host.platform_of(&pinned.host) {
            return Some(known);
        }
        let mut asked = self.asked.lock().await;
        if let Some((_, platform)) = asked.as_ref().filter(|(host, _)| *host == pinned.host) {
            return platform.clone();
        }
        let told = self
            .host
            .platform_told_by(&pinned.host, pinned.api.as_ref());
        let platform = match told.await {
            Ok(platform) => Some(platform),
            Err(err) => {
                let reason = err.without_what_core_said();
                log::info!(
                    "the search fits no platform, {} said none: {reason}",
                    pinned.host
                );
                None
            }
        };
        *asked = Some((pinned.host, platform.clone()));
        platform
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::{local_connection, ConnectionConfig, ConnectionKind, LOCAL_CONNECTION_ID};

    const PLATFORM: &str = "/v0/system/platform";
    const LAB: &str = "lab";

    fn source(api: &FakeCoreApi) -> HostPlatform {
        let api: Arc<dyn CoreApi> = Arc::new(api.clone());
        HostPlatform::new(Host::new(api.clone(), Arc::default()), api)
    }

    #[tokio::test]
    async fn the_platform_is_the_one_of_the_host_in_use() {
        let api = FakeCoreApi::new();
        let source = source(&api);
        for (host, platform) in [(LOCAL_CONNECTION_ID, "darwin/arm64"), (LAB, "linux/amd64")] {
            api.set_active_host(host);
            api.route(
                Method::Get,
                PLATFORM,
                serde_json::json!({ "platform": platform }),
            );
            assert_eq!(source.platform().await.as_deref(), Some(platform), "{host}");
        }
    }

    #[tokio::test]
    async fn a_host_that_said_its_platform_is_not_asked_again() {
        let api = FakeCoreApi::new();
        api.set_active_host(LAB);
        api.route(
            Method::Get,
            PLATFORM,
            serde_json::json!({"platform": "linux/arm64"}),
        );
        let source = source(&api);
        source.host.connect(LAB);
        let lab = ConnectionConfig {
            id: LAB.into(),
            kind: ConnectionKind::Remote,
            ..local_connection()
        };
        source.host.read_platform(&lab, "darwin/arm64").await;
        assert_eq!(source.platform().await.as_deref(), Some("linux/arm64"));
        assert_eq!(api.calls_to(Method::Get, PLATFORM), 1);
    }

    #[tokio::test]
    async fn a_host_without_an_answer_is_asked_once_and_fits_everything() {
        let api = FakeCoreApi::new();
        api.set_active_host(LAB);
        api.route_error(Method::Get, PLATFORM, 404, "404 page not found");
        let source = source(&api);
        assert_eq!(source.platform().await, None);
        assert_eq!(source.platform().await, None);
        assert_eq!(api.calls_to(Method::Get, PLATFORM), 1);
    }
}
