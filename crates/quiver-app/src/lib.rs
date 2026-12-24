//! The Quiver Desktop application crate: the glue between the pure crates
//! (`quiver-core-client`, `quiver-state`, `quiver-arrow-host`, `quiver-platform`,
//! `quiver-release`) and the views. No views live in [`services`].
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod app;
pub mod arrow_windows;
pub mod bridge;
pub mod demo;
pub mod display;
pub mod e2e_bridge;
pub mod fonts;
pub mod instance;
pub mod logging;
pub mod menu;
pub mod model;
pub mod services;
pub mod shell;
pub mod views;
pub mod window;
