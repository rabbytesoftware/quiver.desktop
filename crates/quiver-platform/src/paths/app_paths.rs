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

    pub fn data_dir(&self) -> &Path {
        &self.data
    }

    pub fn log_dir(&self) -> &Path {
        &self.log
    }
}
