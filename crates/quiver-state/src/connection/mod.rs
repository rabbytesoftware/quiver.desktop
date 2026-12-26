mod backend;
#[cfg(any(test, feature = "testing"))]
mod fake;
mod listeners;
mod store;

pub use backend::{Backend, ConnectionsSnapshot};
#[cfg(any(test, feature = "testing"))]
pub use fake::FakeBackend;
pub use listeners::{setup_connection_listeners, ConnectionListeners};
pub use store::{ConnectionState, ConnectionStore};
