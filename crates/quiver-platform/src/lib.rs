#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod clock;
mod error;
pub mod fdlimit;
pub mod menu;
pub mod paths;
mod platform_key;
pub mod secrets;
pub mod settings;
pub mod window;

pub use error::{Error, Result};
pub use menu::{macos_menu, MenuAction, MenuItemSpec, MenuSpec, SubmenuSpec};
pub use paths::{AppPaths, PathEnv, APP_IDENTIFIER};
pub use platform_key::{go_platform, platform_key};
pub use secrets::{
    arrow_secret_account, KeyringStore, MemorySecretStore, SecretStore, KEYRING_SERVICE,
};
pub use settings::{SettingsStore, ARROW_SETTINGS_FILE, LIBRARY_FILE};
