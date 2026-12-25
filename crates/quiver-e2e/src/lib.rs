#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod app;
pub mod client;
pub mod error;
pub mod protocol;
pub mod seen_state;
pub mod server;
pub mod signals;

pub use error::{Error, Result};
