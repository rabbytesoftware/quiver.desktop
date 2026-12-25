#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod console;
mod error;
pub mod local;
pub mod manager;
pub mod remote;
pub mod self_announce;
pub mod stores;
pub mod transport;
pub mod types;

pub use error::{answered, malformed, Error, Result};
pub use local::{LocalConfig, LocalConnection, LocalHost};
pub use manager::{ActiveConnection, Announcing, ConnectionManager, ManagerDeps, Sight};
pub use remote::{
    probe_health, redeem_pairing_code, AddressBook, HttpsOnly, MissingRoutes, NewRoute,
    RemoteConnection,
};
pub use self_announce::{AnnouncedRows, SelfAnnounce, SelfAnnounceConfig};
pub use transport::Transport;
pub use types::{
    should_announce_self, ConnectionConfig, ConnectionKind, ConnectionsState, CoreStatus,
    EventSink, QuiverConnection,
};

#[cfg(test)]
pub(crate) static SOCKET_TESTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
