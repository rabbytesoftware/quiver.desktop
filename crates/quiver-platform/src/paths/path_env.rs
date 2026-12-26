use std::path::PathBuf;

use super::Os;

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
