use std::path::{Path, PathBuf};

use super::{Os, PathEnv, APP_IDENTIFIER};
use crate::{Error, Result};

#[derive(Debug, Clone)]
pub struct AppPaths {
    data: PathBuf,
    log: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Result<Self> {
        Self::from_env(&PathEnv::from_process())
    }

    pub fn from_env(env: &PathEnv) -> Result<Self> {
        match env.os {
            Os::Linux => Self::on_linux(env),
            Os::MacOs => Self::on_macos(env),
            Os::Windows => Self::on_windows(env),
        }
    }

    fn on_linux(env: &PathEnv) -> Result<Self> {
        let share = match &env.xdg_data_home {
            Some(share) => share.clone(),
            None => home_of(env)?.join(".local/share"),
        };
        let state = match &env.xdg_state_home {
            Some(state) if state.has_root() => state.clone(),
            _ => home_of(env)?.join(".local/state"),
        };
        Ok(Self {
            data: share.join(APP_IDENTIFIER),
            log: state.join(APP_IDENTIFIER),
        })
    }

    fn on_macos(env: &PathEnv) -> Result<Self> {
        let library = home_of(env)?.join("Library");
        Ok(Self {
            data: library.join("Application Support").join(APP_IDENTIFIER),
            log: library.join("Logs").join(APP_IDENTIFIER),
        })
    }

    fn on_windows(env: &PathEnv) -> Result<Self> {
        let roaming = env.appdata.as_deref().ok_or(Error::NoHome)?;
        let local = env.local_appdata.as_deref().ok_or(Error::NoHome)?;
        Ok(Self {
            data: roaming.join(APP_IDENTIFIER),
            log: local.join(APP_IDENTIFIER).join("logs"),
        })
    }

    pub fn data_dir(&self) -> &Path {
        &self.data
    }

    pub fn log_dir(&self) -> &Path {
        &self.log
    }
}

fn home_of(env: &PathEnv) -> Result<&Path> {
    env.home.as_deref().ok_or(Error::NoHome)
}
