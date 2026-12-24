//! Wire shapes of the daemon's v0 API and their conversions into domain types
//! (`src/lib/core-store/dtos/v0`). Every nullable list the wire can send is defaulted here, at the boundary.

pub mod arrow;
mod arrow_event;
pub mod collection;
pub mod config;
mod discover_request;
pub mod download;
pub mod extension;
pub mod home;
pub mod manifest;
pub mod methods;
pub mod path;
pub mod platform;
mod platform_inference;
pub mod runtime;
pub mod search;
pub mod switch_request;
pub mod usage;

#[cfg(test)]
mod arrow_tests;
#[cfg(test)]
mod contract_tests;
