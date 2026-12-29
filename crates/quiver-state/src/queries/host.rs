use std::sync::Arc;

use super::host_state::HostState;
use crate::core_api::{CoreApi, CoreApiExt};
use crate::domain::{ConnectionConfig, ConnectionKind};
use crate::dto::platform::PlatformDto;
use crate::observable::Store;
use crate::Result;

const PLATFORM_PATH: &str = "/v0/system/platform";

#[derive(Clone)]
pub struct Host {
    api: Arc<dyn CoreApi>,
    state: Store<HostState>,
}

async fn fetch_platform(api: &dyn CoreApi) -> Result<String> {
    Ok(api.get::<PlatformDto>(PLATFORM_PATH).await?.platform)
}

impl Host {
    pub fn new(api: Arc<dyn CoreApi>) -> Self {
        Self {
            api,
            state: Store::default(),
        }
    }

    pub fn store(&self) -> &Store<HostState> {
        &self.state
    }

    pub fn id(&self) -> String {
        self.state.read(|s| s.id.clone())
    }

    pub fn platform(&self) -> Option<String> {
        self.state.read(|s| s.platform.clone())
    }

    pub async fn platform_told_by(
        &self,
        host: &str,
        api: &dyn CoreApi,
    ) -> Result<String> {
        match self.platform_of(host) {
            Some(platform) => Ok(platform),
            None => fetch_platform(api).await,
        }
    }

    pub fn platform_of(
        &self,
        host: &str,
    ) -> Option<String> {
        self.state.read(|s| match s.id == host {
            true => s.platform.clone(),
            false => None,
        })
    }

    pub fn enter(
        &self,
        id: &str,
    ) {
        if self.id() == id {
            return;
        }
        self.state.update(|s| {
            s.platform = None;
            s.id = id.to_string();
        });
    }

    pub fn connect(
        &self,
        id: &str,
    ) {
        self.enter(id);
        self.state.notify();
    }

    pub async fn read_platform(
        &self,
        host: &ConnectionConfig,
        this_computer: &str,
    ) {
        let platform = match (fetch_platform(self.api.as_ref()).await, host.kind) {
            (Ok(platform), _) => Some(platform),
            (Err(_), ConnectionKind::Local) => Some(this_computer.to_string()),
            (Err(err), ConnectionKind::Remote) => {
                let reason = err.without_what_core_said();
                log::info!("host: {} did not say its platform: {reason}", host.id);
                None
            }
        };
        self.state.update(|s| {
            if s.id == host.id {
                s.platform = platform;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::FakeCoreApi;
    use crate::domain::{local_connection, LOCAL_CONNECTION_ID};

    const THIS_COMPUTER: &str = "darwin/arm64";

    fn host(api: &FakeCoreApi) -> Host {
        Host::new(Arc::new(api.clone()))
    }

    fn remote() -> ConnectionConfig {
        ConnectionConfig {
            id: "conn-1".into(),
            kind: ConnectionKind::Remote,
            ..local_connection()
        }
    }

    async fn platform_of(
        api: &FakeCoreApi,
        connection: &ConnectionConfig,
    ) -> Option<String> {
        let host = host(api);
        host.connect(&connection.id);
        host.read_platform(connection, THIS_COMPUTER).await;
        host.platform()
    }

    #[tokio::test]
    async fn the_host_says_its_own_platform() {
        let api = FakeCoreApi::with_examples().unwrap();
        for connection in [local_connection(), remote()] {
            assert_eq!(
                platform_of(&api, &connection).await.as_deref(),
                Some("linux/amd64")
            );
        }
    }

    #[tokio::test]
    async fn a_platform_is_known_only_of_the_host_in_use() {
        let api = FakeCoreApi::with_examples().unwrap();
        let host = host(&api);
        let connection = remote();
        host.connect(&connection.id);
        host.read_platform(&connection, THIS_COMPUTER).await;
        let known = [connection.id.as_str(), LOCAL_CONNECTION_ID].map(|id| host.platform_of(id));
        assert_eq!(known, [Some("linux/amd64".into()), None]);
    }

    #[tokio::test]
    async fn a_host_that_does_not_say_is_this_computer_only_when_it_is_the_local_one() {
        let api = FakeCoreApi::new();
        assert_eq!(
            platform_of(&api, &local_connection()).await.as_deref(),
            Some(THIS_COMPUTER)
        );
        assert_eq!(platform_of(&api, &remote()).await, None);
    }
}
