//! Wires the daemon's streams into the stores (`src/lib/core-store/listeners`): when core says
//! `ready` the catalog and runtime streams start against the active connection; on `starting`
//! everything is torn down and reset. Generations make sure a superseded start never lands.

mod announce;
mod announced_rows;
mod catalog_stream;
mod download_stream;
mod followed_downloads;
mod host_link;
mod last_returns;
mod library_keeper;
mod queue_asker;
mod runtime_stream;
mod seen;
mod streams;
mod tree_follower;

pub use announce::{active_connection_kind, should_announce, SelfAnnounceHook};
pub use announced_rows::AnnouncedRows;
pub use streams::{setup_listeners, ListenerDeps, Listeners};

#[cfg(test)]
mod tests;
