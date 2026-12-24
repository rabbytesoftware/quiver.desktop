pub mod app;
pub mod arrow_windows;
pub mod arrows;
pub mod checks;
pub mod core_update;
pub mod daemon;
pub mod desktop;
pub mod env;
pub mod events;
pub mod home;
mod leftovers;
pub mod lifecycle;
pub mod procs;
pub mod sandbox;
pub mod upstream;
pub mod wire;

pub const NS_CORE: &str = "github.com/rabbytesoftware/quiver.core";
pub const NS_DESKTOP: &str = "github.com/rabbytesoftware/quiver.desktop";
