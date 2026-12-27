use std::future::Future;
use std::sync::Arc;

use quiver_core_client::{MissingRoutes, NewRoute};

use super::host_state::HostState;
use crate::core_api::{ApiError, CoreApi, CoreApiExt};
use crate::domain::{ConnectionConfig, ConnectionKind};
use crate::dto::platform::PlatformDto;
use crate::observable::Store;
use crate::{Error, Result};

const PLATFORM_PATH: &str = "/v0/system/platform";
const NOT_FOUND: u16 = 404;

#[derive(Clone)]
pub struct Host {
    api: Arc<dyn CoreApi>,
    missing: Arc<MissingRoutes>,
    state: Store<HostState>,
}

async fn fetch_platform(api: &dyn CoreApi) -> Result<String> {
    Ok(api.get::<PlatformDto>(PLATFORM_PATH).await?.platform)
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
        if !answer.as_ref().is_err_and(is_unknown_route) {
            return answer;
        }
        self.missing.remember(&host, route);
        self.state.notify();
        Err(Error::OldCore)
    }

    async fn ask_platform(&self) -> Result<String> {
        let read = fetch_platform(self.api.as_ref());
        self.ask(NewRoute::Platform, read).await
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
        self.missing.forget(id);
        self.enter(id);
        self.state.notify();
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

#[cfg(any(test, feature = "testing"))]
impl Host {
    pub async fn lose(
        &self,
        route: NewRoute,
    ) {
        let unknown = ApiError::new("404 page not found", NOT_FOUND);
        let answer: Result<()> = self.ask(route, async { Err(unknown.into()) }).await;
        debug_assert!(answer.is_err(), "the host answered");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::domain::{local_connection, LOCAL_CONNECTION_ID};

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
        let unanswered = host.ask(NewRoute::Usage, plain).await;
        assert_eq!(unanswered.err(), Some(Error::OldCore));
        assert!(!host.supports(NewRoute::Usage));
        assert!(host.supports(NewRoute::Switch));
    }

    #[tokio::test]
    async fn a_new_connection_may_answer_what_the_last_could_not() {
        let api = FakeCoreApi::new();
        let host = host(&api);
        let plain = api.get::<PlatformDto>("/v0/x");
        let _ = host.ask(NewRoute::Switch, plain).await;
        assert!(!host.supports(NewRoute::Switch));
        let before = host.store().revision();
        host.connect(LOCAL_CONNECTION_ID);
        assert!(host.supports(NewRoute::Switch));
        assert!(host.store().revision() > before);
        assert_eq!(api.calls_to(Method::Get, "/v0/x"), 1);
    }
}
