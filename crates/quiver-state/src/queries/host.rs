use std::future::Future;
use std::sync::Arc;

use quiver_core_client::{MissingRoutes, NewRoute};

use crate::core_api::{ApiError, CoreApi, CoreApiExt};
use crate::domain::{ConnectionConfig, ConnectionKind, LOCAL_CONNECTION_ID};
use crate::dto::platform::PlatformDto;
use crate::observable::Store;
use crate::{Error, Result};

const PLATFORM_PATH: &str = "/v0/system/platform";
const NOT_FOUND: u16 = 404;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostState {
    pub id: String,
    pub platform: Option<String>,
    pub connected: u64,
}

impl Default for HostState {
    fn default() -> Self {
        Self {
            id: LOCAL_CONNECTION_ID.into(),
            platform: None,
            connected: 0,
        }
    }
}

#[derive(Clone)]
pub struct Host {
    api: Arc<dyn CoreApi>,
    missing: Arc<MissingRoutes>,
    state: Store<HostState>,
}

fn is_unknown_route(err: &Error) -> bool {
    matches!(
        err,
        Error::Api(ApiError {
            status: NOT_FOUND,
            code: None,
            ..
        })
    )
}

impl Host {
    pub fn new(
        api: Arc<dyn CoreApi>,
        missing: Arc<MissingRoutes>,
    ) -> Self {
        Self {
            api,
            missing,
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

    pub fn supports(
        &self,
        route: NewRoute,
    ) -> bool {
        !self.missing.is_missing(&self.id(), route)
    }

    pub async fn ask<T>(
        &self,
        route: NewRoute,
        request: impl Future<Output = Result<T>>,
    ) -> Result<T> {
        let host = self.id();
        let answer = request.await;
        if answer.as_ref().is_err_and(is_unknown_route) {
            self.missing.remember(&host, route);
            self.state.notify();
        }
        answer
    }

    async fn ask_platform(&self) -> Result<String> {
        let read = self.api.get::<PlatformDto>(PLATFORM_PATH);
        Ok(self.ask(NewRoute::Platform, read).await?.platform)
    }

    pub fn connect(
        &self,
        id: &str,
    ) {
        self.missing.forget(id);
        self.state.update(|s| {
            s.platform = s.platform.take().filter(|_| s.id == id);
            s.id = id.to_string();
            s.connected += 1;
        });
    }

    pub async fn read_platform(
        &self,
        host: &ConnectionConfig,
        this_computer: &str,
    ) {
        let platform = match (self.ask_platform().await, host.kind) {
            (Ok(platform), _) => Some(platform),
            (Err(_), ConnectionKind::Local) => Some(this_computer.to_string()),
            (Err(err), ConnectionKind::Remote) => {
                log::info!("host: {} did not say its platform: {err}", host.id);
                None
            }
        };
        self.state.update(|s| {
            if s.id == host.id {
                s.platform = platform;
            }
        });
    }

    pub fn connected(&self) -> u64 {
        self.state.read(|s| s.connected)
    }

    pub async fn wait_connected_after(
        &self,
        seen: u64,
    ) {
        let mut changes = self.state.subscribe();
        while self.connected() == seen {
            if changes.changed().await.is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::local_connection;

    const THIS_COMPUTER: &str = "darwin/arm64";

    fn host(api: &FakeCoreApi) -> Host {
        Host::new(Arc::new(api.clone()), Arc::default())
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
    async fn an_older_host_is_this_computer_only_when_it_is_the_local_one() {
        let api = FakeCoreApi::new();
        assert_eq!(
            platform_of(&api, &local_connection()).await.as_deref(),
            Some(THIS_COMPUTER)
        );
        assert_eq!(platform_of(&api, &remote()).await, None);
    }

    #[tokio::test]
    async fn only_a_404_without_a_code_says_the_host_cannot_do_it() {
        let api = FakeCoreApi::new();
        let host = host(&api);
        let coded = ApiError {
            code: Some("not_found".into()),
            ..ApiError::new("no such arrow", 404)
        };
        let answer: Result<()> = host.ask(NewRoute::Usage, async { Err(coded.into()) }).await;
        assert!(answer.is_err() && host.supports(NewRoute::Usage));

        let plain = api.get::<PlatformDto>("/v0/arrow/a/usage");
        assert!(host.ask(NewRoute::Usage, plain).await.is_err());
        assert!(!host.supports(NewRoute::Usage));
        assert!(host.supports(NewRoute::Switch));
    }

    #[tokio::test]
    async fn a_new_connection_asks_the_host_again_and_wakes_who_waits_for_it() {
        let api = FakeCoreApi::new();
        let host = host(&api);
        let plain = api.get::<PlatformDto>("/v0/x");
        let _ = host.ask(NewRoute::Switch, plain).await;
        let seen = host.connected();
        let waiting = host.clone();
        let waits = tokio::spawn(async move { waiting.wait_connected_after(seen).await });
        host.connect(LOCAL_CONNECTION_ID);
        waits.await.unwrap();
        assert!(host.supports(NewRoute::Switch));
        assert_eq!(api.calls_to(Method::Get, "/v0/x"), 1);
    }
}
