use std::sync::Arc;

use async_trait::async_trait;
use quiver_core_client::{Announcing, ConnectionManager};
use quiver_state::connection::{Backend, ConnectionsSnapshot};
use quiver_state::domain::{ConnectionConfig, ConnectionStatus};
use quiver_state::remote::AddressProblem;
use quiver_state::{Error, Result};
use tokio::sync::mpsc::UnboundedReceiver;

use super::events::{config_of, snapshot_of, ChannelEvents};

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

fn backend_error(err: quiver_core_client::Error) -> Error {
    match err {
        quiver_core_client::Error::Certificate { host } => Error::Certificate { host },
        quiver_core_client::Error::OnlyOverHttps { host, .. } => Error::OnlyOverHttps { host },
        quiver_core_client::Error::Superseded => Error::Superseded,
        quiver_core_client::Error::ConnectionNotFound(_) => Error::HostRemoved,
        _ => Error::Backend(err.to_string()),
    }
}

async fn tell_when_announced(
    id: String,
    announcing: Announcing,
) {
    if let Some(announcing) = announcing {
        if let Err(error) = announcing.await {
            log::warn!("announcing Quiver to {id} broke off: {error}");
        }
    }
    crate::e2e_bridge::signal(&format!("connection.announced:{id}"));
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
        tokio::spawn(tell_when_announced(id.to_owned(), announcing));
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
    use quiver_core_client::Error as CoreError;

    use super::*;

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
        let wanted = Error::Backend("connect failed: refused".into());
        assert_eq!(backend_error(down), wanted);
    }
}
