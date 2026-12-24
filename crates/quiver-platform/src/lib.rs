#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod colour;
mod error;
pub mod fdlimit;
pub mod links;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod menu;
pub mod paths;
pub mod placement;
mod platform_key;
pub mod secrets;
pub mod settings;
mod tone;
pub mod window;
#[cfg(windows)]
pub mod windows;

pub use colour::Colour;
pub use error::{Error, Result};
pub use menu::{macos_menu, MenuAction, MenuItemSpec, MenuSpec, SubmenuSpec};
pub use paths::{AppPaths, PathEnv, APP_IDENTIFIER};
pub use platform_key::{go_platform, platform_key};
pub use secrets::{KeyringStore, MemorySecretStore, SecretStore, KEYRING_SERVICE};
pub use settings::SettingsStore;
pub use tone::Tone;
