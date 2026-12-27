use std::path::PathBuf;

use super::host::{dev_quiver_home, local_host, LocalHost};
use super::StarterId;

#[derive(Debug, Clone)]
pub struct LocalConfig {
    pub(super) host: LocalHost,
    pub(super) dev_home: Option<PathBuf>,
    pub(super) bundled_binary: Option<PathBuf>,
    pub(super) started_by: StarterId,
}

impl LocalConfig {
    pub fn new(
        dev_checkout: Option<&str>,
        bundled_binary: Option<PathBuf>,
    ) -> Self {
        Self {
            host: local_host(dev_checkout),
            dev_home: dev_checkout.map(dev_quiver_home),
            bundled_binary,
            started_by: StarterId::new(),
        }
    }

    pub fn taking_over(
        self,
        kept: &str,
    ) -> Self {
        let started_by = StarterId::taken_over(kept).unwrap_or(self.started_by);
        Self { started_by, ..self }
    }

    pub fn starter(&self) -> String {
        self.started_by.to_string()
    }

    pub fn bundled_next_to_current_exe() -> Option<PathBuf> {
        let name = if cfg!(windows) {
            "quiver.exe"
        } else {
            "quiver"
        };
        let path = std::env::current_exe().ok()?.parent()?.join(name);
        path.exists().then_some(path)
    }

    pub fn host(&self) -> &LocalHost {
        &self.host
    }

    pub(super) fn host_arg(&self) -> String {
        match self.dev_home {
            Some(_) => self.host.address(),
            None => self.host.address_core_would_take(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shipped_build_never_scopes_the_daemon_away_from_the_real_home() {
        let config = LocalConfig::new(None, None);
        assert_eq!(config.dev_home, None);
        #[cfg(unix)]
        assert_eq!(config.host_arg(), "unix://");
    }

    #[test]
    fn a_dev_build_scopes_the_daemon_to_its_own_checkout() {
        let config = LocalConfig::new(Some("/work/quiver"), Some(PathBuf::from("/opt/quiver")));
        assert_eq!(config.dev_home, Some(PathBuf::from("/work/quiver/.quiver")));
        assert_eq!(config.bundled_binary, Some(PathBuf::from("/opt/quiver")));
        #[cfg(unix)]
        assert!(config.host_arg().starts_with("unix:///"));
    }
}
