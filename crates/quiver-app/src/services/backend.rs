use std::sync::Arc;

use async_trait::async_trait;
use quiver_core_client::{Announcing, ConnectionManager, Error as CoreError};
use quiver_state::connection::{Backend, ConnectionsSnapshot};
use quiver_state::domain::{ConnectionConfig, ConnectionStatus};
use quiver_state::remote::AddressProblem;
use quiver_state::{Error, Result};
use tokio::sync::mpsc::UnboundedReceiver;

use super::events::{config_of, snapshot_of, ChannelEvents};

const PAIRING_ANSWER: &str = "the answer to the pairing code";

pub struct NativeBackend {
    manager: Arc<ConnectionManager>,
    events: Arc<ChannelEvents>,
    platform: String,
}

impl NativeBackend {
    pub fn new(
        manager: Arc<ConnectionManager>,
        events: Arc<ChannelEvents>,
        platform: String,
    ) -> Self {
        Self {
            manager,
            events,
            platform,
        }
    }
}

fn backend_error(err: CoreError) -> Error {
    match err {
        CoreError::Certificate { host } => Error::Certificate { host },
        CoreError::OnlyOverHttps { host, .. } => Error::OnlyOverHttps { host },
        CoreError::Superseded => Error::Superseded,
        CoreError::ConnectionNotFound(_) => Error::HostRemoved,
        CoreError::PairingRefused(_) => Error::PairingRefused,
        CoreError::Pairing(message) => Error::Decode {
            what: PAIRING_ANSWER,
            message,
        },
        CoreError::CannotRemoveLocal
        | CoreError::CannotRenameLocal
        | CoreError::Health(_)
        | CoreError::Settings(_)
        | CoreError::Secret(_)
        | CoreError::Daemon(_) => Error::Backend(err.to_string()),
        _ => Error::Unreachable(err.to_string()),
    }
}

pub(super) async fn tell_when_announced(
    id: String,
    announcing: Announcing,
    tell: impl FnOnce(&str),
) {
    if let Some(announcing) = announcing {
        if let Err(error) = announcing.await {
            log::warn!("announcing Quiver to {id} broke off: {error}");
        }
    }
    tell(&format!("connection.announced:{id}"));
}

#[async_trait]
impl Backend for NativeBackend {
    async fn get_connections(&self) -> Result<ConnectionsSnapshot> {
        Ok(snapshot_of(&self.manager.get_connections().await))
    }

    fn on_core_status(&self) -> UnboundedReceiver<ConnectionStatus> {
        self.events.subscribe_status()
    }

    fn problem(&self) -> Option<AddressProblem> {
        let error = backend_error(self.manager.reason_it_is_lost()?);
        Some(AddressProblem::from(error)).filter(|problem| *problem != AddressProblem::Unreachable)
    }

    fn on_connections_changed(&self) -> UnboundedReceiver<ConnectionsSnapshot> {
        self.events.subscribe_connections()
    }

    async fn get_platform(&self) -> Result<String> {
        Ok(self.platform.clone())
    }

    async fn check_remote_health(
        &self,
        url: &str,
    ) -> Result<String> {
        self.manager
            .check_remote_health(url)
            .await
            .map_err(backend_error)
    }

    async fn add_connection(
        &self,
        name: &str,
        url: &str,
        code: &str,
    ) -> Result<ConnectionConfig> {
        self.manager
            .add_connection(name.into(), url.into(), code.into())
            .await
            .map(config_of)
            .map_err(backend_error)
    }

    async fn remove_connection(
        &self,
        id: &str,
    ) -> Result<()> {
        self.manager
            .remove_connection(id)
            .await
            .map_err(backend_error)
    }

    async fn switch_connection(
        &self,
        id: &str,
    ) -> Result<()> {
        let announcing = self
            .manager
            .switch_connection(id)
            .await
            .map_err(backend_error)?;
        tokio::spawn(tell_when_announced(
            id.to_owned(),
            announcing,
            crate::e2e_bridge::signal,
        ));
        Ok(())
    }

    async fn rename_connection(
        &self,
        id: &str,
        name: &str,
    ) -> Result<()> {
        self.manager
            .rename_connection(id, name.into())
            .await
            .map_err(backend_error)
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

    use super::*;

    async fn heard_of(
        announcing: impl FnOnce(UnboundedSender<String>) -> Announcing
    ) -> Vec<String> {
        let (say, mut heard) = unbounded_channel();
        let announcing = announcing(say.clone());
        let tell = move |signal: &str| say.send(signal.to_owned()).unwrap();
        tell_when_announced("box".into(), announcing, tell).await;
        let mut all = Vec::new();
        while let Some(signal) = heard.recv().await {
            all.push(signal);
        }
        all
    }

    #[tokio::test]
    async fn an_announcing_is_told_once_it_is_over() {
        let heard = heard_of(|say| {
            Some(tokio::spawn(async move {
                say.send("announced".into()).unwrap();
            }))
        });
        assert_eq!(heard.await, ["announced", "connection.announced:box"]);
    }

    #[tokio::test]
    async fn an_announcing_that_was_left_out_or_broke_off_is_told_too() {
        assert_eq!(heard_of(|_| None).await, ["connection.announced:box"]);
        let broken = |_| {
            let announcing = tokio::spawn(std::future::pending());
            announcing.abort();
            Some(announcing)
        };
        assert_eq!(heard_of(broken).await, ["connection.announced:box"]);
    }

    #[test]
    fn what_the_screens_name_keeps_its_host_on_the_way_there() {
        let certificate = CoreError::Certificate { host: "h".into() };
        let wanted = Error::Certificate { host: "h".into() };
        assert_eq!(backend_error(certificate), wanted);
        let nobody = CoreError::OnlyOverHttps {
            host: "h".into(),
            reason: Box::new(CoreError::Connect("refused".into())),
        };
        let wanted = Error::OnlyOverHttps { host: "h".into() };
        assert_eq!(backend_error(nobody), wanted);
        let down = CoreError::Connect("refused".into());
        let wanted = Error::Unreachable("connect failed: refused".into());
        assert_eq!(backend_error(down), wanted);
        let refused = backend_error(CoreError::PairingRefused(401));
        assert_eq!(refused, Error::PairingRefused);
        let odd = CoreError::Pairing("no token in response".into());
        let wanted = Error::Decode {
            what: PAIRING_ANSWER,
            message: "no token in response".into(),
        };
        assert_eq!(backend_error(odd), wanted);
        let ill = CoreError::Health("the health check answered 503".into());
        let wanted = Error::Backend("the health check answered 503".into());
        assert_eq!(backend_error(ill), wanted);
        let full = CoreError::Settings("no room left".into());
        assert_eq!(backend_error(full), Error::Backend("no room left".into()));
    }
}
