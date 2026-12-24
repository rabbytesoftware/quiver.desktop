//! Everything between Quiver Desktop and a quiver.core daemon, with no UI and
//! no Tauri: this crate is what the application and `quiver-state` talk to.
//!
//! * [`transport`]: one request-shaped [`Transport`] over a unix socket, a
//!   Windows named pipe or https with a bearer token.
//! * [`local`]: spawn, supervise and stop the sidecar daemon this app owns
//!   ([`LocalConfig`], [`LocalConnection`]); it never kills a daemon it did not
//!   start.
//! * [`remote`]: a daemon somebody else runs ([`RemoteConnection`]), pairing
//!   codes ([`redeem_pairing_code`]) and the reachability probe.
//! * [`manager`]: [`ConnectionManager`] keeps local plus saved remotes, the
//!   active one, and switches between them. Persistence and secrets sit behind
//!   [`stores::SettingsStore`] / [`stores::SecretStore`]; events behind
//!   [`EventSink`].
//! * [`proxy`], [`bridge`], [`console`]: the `quiver://` request proxy, the
//!   WebSocket bridge and streamed console execution, all over the active
//!   transport.
//! * [`self_announce`]: registers quiver.desktop in the LOCAL daemon's catalog.
//!   [`should_announce_self`] is the policy that keeps remote connections out.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod bridge;
pub mod console;
mod error;
pub mod local;
pub mod manager;
pub mod proxy;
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
