//! Plain domain types, ported from `src/domain/*.ts`. Wire-shaped (serde) because
//! several of them travel through the daemon's JSON unchanged.

pub mod arrow;
mod arrow_state;
pub mod collection;
pub mod connection;
pub mod detail;
pub mod download;
#[cfg(test)]
mod example_step;
pub mod extension;
pub mod home;
pub mod method;
pub mod platform_inference;
pub mod release;
mod runs;
pub mod search;
pub mod step;
pub mod usage;

pub use arrow::*;
pub use arrow_state::ArrowState;
pub use collection::*;
pub use connection::*;
pub use detail::*;
pub use download::*;
#[cfg(test)]
pub(crate) use example_step::*;
pub use extension::*;
pub use home::*;
pub use method::*;
pub use platform_inference::*;
pub use release::*;
pub use search::*;
pub use step::*;
pub use usage::*;
