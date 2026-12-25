use async_trait::async_trait;
use tokio::sync::mpsc::UnboundedReceiver;

use crate::domain::{ConnectionConfig, ConnectionStatus};
use crate::remote::AddressProblem;
use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionsSnapshot {
    pub connections: Vec<ConnectionConfig>,
    pub active_id: String,
}

#[async_trait]
pub trait Backend: Send + Sync {
    async fn get_connections(&self) -> Result<ConnectionsSnapshot>;

    fn on_core_status(&self) -> UnboundedReceiver<ConnectionStatus>;

    fn problem(&self) -> Option<AddressProblem>;

    fn on_connections_changed(&self) -> UnboundedReceiver<ConnectionsSnapshot>;

    async fn get_platform(&self) -> Result<String>;

    async fn check_remote_health(
        &self,
        url: &str,
    ) -> Result<String>;
    async fn add_connection(
        &self,
        name: &str,
        url: &str,
        code: &str,
    ) -> Result<ConnectionConfig>;
    async fn remove_connection(
        &self,
        id: &str,
    ) -> Result<()>;
    async fn switch_connection(
        &self,
        id: &str,
    ) -> Result<()>;
    async fn rename_connection(
        &self,
        id: &str,
        name: &str,
    ) -> Result<()>;
}
