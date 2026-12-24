use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::transport::Transport;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CoreStatus {
    Starting,
    Ready,
    Disconnected,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionKind {
    Local,
    Remote,
}

pub fn should_announce_self(kind: ConnectionKind) -> bool {
    kind == ConnectionKind::Local
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConnectionConfig {
    pub id: String,
    pub name: String,
    pub kind: ConnectionKind,
    pub url: Option<String>,
    pub api_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConnectionsState {
    pub connections: Vec<ConnectionConfig>,
    pub active_id: String,
}

pub trait EventSink: Send + Sync + 'static {
    fn emit_core_status(
        &self,
        status: CoreStatus,
    );
    fn emit_connection_changed(
        &self,
        state: &ConnectionsState,
    );
}

#[async_trait]
#[allow(clippy::double_must_use)]
pub trait QuiverConnection: Send + Sync {
    async fn start(&self) -> CoreStatus;
    async fn teardown(&self);
    async fn quit(&self) {
        self.teardown().await;
    }
    fn transport(&self) -> Arc<dyn Transport>;
    fn config(&self) -> &ConnectionConfig;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_status_serializes_to_snake_case() {
        let json = serde_json::to_string(&CoreStatus::Disconnected).unwrap();
        assert_eq!(json, r#""disconnected""#);
    }

    #[test]
    fn kind_keeps_its_wire_spelling() {
        assert_eq!(
            serde_json::to_string(&ConnectionKind::Local).unwrap(),
            r#""local""#
        );
        let cfg: ConnectionConfig = serde_json::from_str(
            r#"{"id":"a","name":"A","kind":"remote","url":"http://x","api_version":"v0"}"#,
        )
        .unwrap();
        assert_eq!(cfg.kind, ConnectionKind::Remote);
    }

    #[test]
    fn only_the_local_connection_announces_itself() {
        assert!(should_announce_self(ConnectionKind::Local));
        assert!(!should_announce_self(ConnectionKind::Remote));
    }
}
