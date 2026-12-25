#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod behind_windows;
pub mod clock;
mod colour;
mod dialog_words;
pub mod downloads;
mod error;
pub mod fdlimit;
pub mod instance;
pub mod links;
#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod menu;
pub mod motion;
#[cfg(any(windows, target_os = "macos", test))]
pub mod page_dialogs;
mod page_speaker;
pub mod paths;
pub mod placement;
mod platform_key;
pub mod presence;
mod private_file;
mod question;
pub mod secrets;
pub mod settings;
mod tone;
pub mod window;
#[cfg(windows)]
pub mod windows;

pub use colour::Colour;
pub use dialog_words::DialogWords;
pub use error::{Error, Result};
pub use menu::{macos_menu, MenuAction, MenuItemSpec, MenuSpec, SubmenuSpec};
pub use page_speaker::PageSpeaker;
pub use paths::{AppPaths, PathEnv, APP_IDENTIFIER};
pub use platform_key::{go_platform, platform_key};
pub use private_file::keep_private;
pub use question::Question;
pub use secrets::{
    arrow_secret_account, KeyringStore, MemorySecretStore, SecretStore, KEYRING_SERVICE,
};
pub use settings::{SettingsStore, ARROW_SETTINGS_FILE, LIBRARY_FILE};
pub use tone::Tone;
