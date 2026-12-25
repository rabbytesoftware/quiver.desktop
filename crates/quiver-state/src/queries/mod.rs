//! Reads and writes against the daemon (`src/lib/core-store/queries` and `mutations`), without
//! TanStack: plain async functions, a [`QueryClient`] that remembers invalidations and cached
//! data (for optimistic updates), and [`Query`] to hold a result a view renders.

pub mod arrow;
pub mod client;
pub mod collection;
pub mod download_mutations;
pub mod home;
pub mod home_feed;
pub mod host;
mod host_state;
pub mod keys;
pub mod mutations;
pub mod query;
mod read_moment;
mod switch_outcome;
pub mod usage;

pub use client::QueryClient;
pub use download_mutations::DownloadMutations;
pub use host::Host;
pub use host_state::HostState;
pub use query::{Query, QueryState};
pub use switch_outcome::SwitchOutcome;
