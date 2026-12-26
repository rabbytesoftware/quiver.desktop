use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio::sync::mpsc::UnboundedSender;

use crate::connection::ConnectionsSnapshot;
use crate::domain::ConnectionStatus;
use crate::remote::AddressProblem;
use crate::Result;

type SnapshotFuture = Pin<Box<dyn Future<Output = Result<ConnectionsSnapshot>> + Send>>;
type SwitchFuture = Pin<Box<dyn Future<Output = Result<()>> + Send>>;
type SwitchFn = Arc<dyn Fn(String) -> SwitchFuture + Send + Sync>;
type SnapshotFn = Arc<dyn Fn() -> SnapshotFuture + Send + Sync>;

pub(super) struct FakeState {
    pub(super) get_connections: SnapshotFn,
    pub(super) switch: Option<SwitchFn>,
    pub(super) status: Vec<UnboundedSender<ConnectionStatus>>,
    pub(super) changed: Vec<UnboundedSender<ConnectionsSnapshot>>,
    pub(super) calls: Vec<String>,
    pub(super) refused_host: Option<String>,
    pub(super) problem: Option<AddressProblem>,
}
