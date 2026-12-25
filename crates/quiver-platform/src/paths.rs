//! Where the app keeps things, per OS.
//!
//! The locations are the ones Tauri's path resolver produced for the bundle
//! identifier in `tauri.conf.json`, so a user upgrading from the Tauri build
//! finds their existing settings. The environment is a parameter ([`PathEnv`])
//! so every OS's answer is testable on any host.

use std::path::{Path, PathBuf};

use crate::{Error, Result};

/// `identifier` in `src-tauri/tauri.conf.json`. Changing it orphans every
/// existing user's settings.
pub const APP_IDENTIFIER: &str = "com.rabbytesoftware.quiver";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    MacOs,
    Windows,
}

impl Os {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

#[derive(Debug, Clone)]
pub struct PathEnv {
    pub os: Os,
    pub home: Option<PathBuf>,
    pub xdg_data_home: Option<PathBuf>,
    pub xdg_state_home: Option<PathBuf>,
    pub appdata: Option<PathBuf>,
    pub local_appdata: Option<PathBuf>,
}

fn var_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

impl PathEnv {
    pub fn from_process() -> Self {
        Self {
            os: Os::current(),
            home: var_path("HOME").or_else(|| var_path("USERPROFILE")),
            xdg_data_home: var_path("XDG_DATA_HOME"),
            xdg_state_home: var_path("XDG_STATE_HOME"),
            appdata: var_path("APPDATA"),
            local_appdata: var_path("LOCALAPPDATA"),
        }
    }
}

/// Every directory the app uses, resolved once.
#[derive(Debug, Clone)]
pub struct AppPaths {
    data: PathBuf,
    log: PathBuf,
}

impl AppPaths {
    /// Resolves against this process's environment.
    pub fn resolve() -> Result<Self> {
        Self::from_env(&PathEnv::from_process())
    }

    pub fn from_env(env: &PathEnv) -> Result<Self> {
        let home = env.home.as_deref();
        let need_home = || home.ok_or(Error::NoHome);
        let (data, log) = match env.os {
            Os::Linux => {
                let share = match &env.xdg_data_home {
                    Some(p) => p.clone(),
                    None => need_home()?.join(".local/share"),
                };
                let state = match &env.xdg_state_home {
                    Some(p) if p.has_root() => p.clone(),
                    _ => need_home()?.join(".local/state"),
                };
                (share.join(APP_IDENTIFIER), state.join(APP_IDENTIFIER))
            }
            Os::MacOs => {
                let lib = need_home()?.join("Library");
                (
                    lib.join("Application Support").join(APP_IDENTIFIER),
                    lib.join("Logs").join(APP_IDENTIFIER),
                )
            }
            Os::Windows => {
                let roaming = env.appdata.clone().ok_or(Error::NoHome)?;
                let local = env.local_appdata.clone().ok_or(Error::NoHome)?;
                (
                    roaming.join(APP_IDENTIFIER),
                    local.join(APP_IDENTIFIER).join("logs"),
                )
            }
        };
        Ok(Self { data, log })
    }

    /// Settings files live here (`connections.json`, `device.json`).
    pub fn data_dir(&self) -> &Path {
        &self.data
    }

    pub fn log_dir(&self) -> &Path {
        &self.log
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The desktop shell ties a window to its menu entry and icon by the window's app id, which is this
    /// constant: the Linux entry, its file name and its icons must all carry it.
    #[test]
    fn the_linux_desktop_entry_and_icons_are_named_by_the_app_identifier() {
        let entry = include_str!("../../../installer/linux/com.rabbytesoftware.quiver.desktop");
        assert_eq!(APP_IDENTIFIER, "com.rabbytesoftware.quiver");
        assert!(entry.lines().any(|l| l == format!("Icon={APP_IDENTIFIER}")));
        assert!(entry
            .lines()
            .any(|l| l == format!("StartupWMClass={APP_IDENTIFIER}")));
        let largest = include_bytes!(
            "../../../installer/icons/hicolor/512x512/apps/com.rabbytesoftware.quiver.png"
        );
        assert!(largest.starts_with(b"\x89PNG"));
    }

    fn env(os: Os) -> PathEnv {
        PathEnv {
            os,
            home: Some("/home/u".into()),
            xdg_data_home: None,
            xdg_state_home: None,
            appdata: Some(r"C:\Users\u\AppData\Roaming".into()),
            local_appdata: Some(r"C:\Users\u\AppData\Local".into()),
        }
    }

    #[test]
    fn the_identifier_stays_or_every_data_folder_is_lost() {
        // Changing it orphans every user's data directory (the former tauri.conf.json `identifier`).
        assert_eq!(APP_IDENTIFIER, "com.rabbytesoftware.quiver");
    }

    #[test]
    fn linux_follows_xdg_with_home_fallbacks() {
        let p = AppPaths::from_env(&env(Os::Linux)).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new("/home/u/.local/share/com.rabbytesoftware.quiver")
        );
        assert_eq!(
            p.log_dir(),
            Path::new("/home/u/.local/state/com.rabbytesoftware.quiver")
        );

        let mut e = env(Os::Linux);
        e.xdg_data_home = Some("/x/data".into());
        e.xdg_state_home = Some("/x/state".into());
        let p = AppPaths::from_env(&e).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new("/x/data/com.rabbytesoftware.quiver")
        );
        assert_eq!(
            p.log_dir(),
            Path::new("/x/state/com.rabbytesoftware.quiver")
        );
    }

    #[test]
    fn a_state_folder_that_is_relative_is_ignored() {
        let mut e = env(Os::Linux);
        e.xdg_state_home = Some("state".into());
        assert_eq!(
            AppPaths::from_env(&e).unwrap().log_dir(),
            Path::new("/home/u/.local/state/com.rabbytesoftware.quiver")
        );
    }

    #[test]
    fn macos_uses_library_directories() {
        let p = AppPaths::from_env(&env(Os::MacOs)).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new("/home/u/Library/Application Support/com.rabbytesoftware.quiver")
        );
        assert_eq!(
            p.log_dir(),
            Path::new("/home/u/Library/Logs/com.rabbytesoftware.quiver")
        );
    }

    #[test]
    fn windows_uses_roaming_for_data_and_local_for_logs() {
        let p = AppPaths::from_env(&env(Os::Windows)).unwrap();
        assert_eq!(
            p.data_dir(),
            Path::new(r"C:\Users\u\AppData\Roaming").join(APP_IDENTIFIER)
        );
        assert_eq!(
            p.log_dir(),
            Path::new(r"C:\Users\u\AppData\Local")
                .join(APP_IDENTIFIER)
                .join("logs")
        );
    }

    #[test]
    fn a_missing_home_is_an_error_where_it_is_needed() {
        let mut e = env(Os::Linux);
        e.home = None;
        assert!(matches!(AppPaths::from_env(&e), Err(Error::NoHome)));
    }
}
