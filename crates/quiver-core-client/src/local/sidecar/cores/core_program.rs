use std::path::{Path, PathBuf};
use std::process::Stdio;

use async_trait::async_trait;
use tokio::process::Command;

use super::build_number::build_number;
use super::newer_core::newer_core;
use super::running_core::RunningCore;
use super::{CoreProcess, StartsCore};
use crate::local::sidecar::home::{effective_home, resolve_binary_path};
use crate::local::LocalConfig;
use crate::{Error, Result};

const STARTED_BY: &str = "QUIVER_STARTED_BY";
const HOME: &str = "QUIVER_HOME";
const VERSION: &str = "--version";
#[cfg(windows)]
const NO_CONSOLE_WINDOW: u32 = 0x0800_0000;

impl LocalConfig {
    fn command(
        &self,
        program: &Path,
    ) -> Command {
        let mut command = Command::new(program);
        command.stdin(Stdio::null());
        #[cfg(windows)]
        command.creation_flags(NO_CONSOLE_WINDOW);
        if let Some(home) = &self.dev_home {
            command.env(HOME, home);
        }
        command
    }

    fn asks_its_build(
        &self,
        program: &Path,
    ) -> Command {
        let mut ask = self.command(program);
        ask.arg(VERSION);
        ask
    }

    async fn program(&self) -> Result<PathBuf> {
        let home = effective_home(self.dev_home.as_deref());
        match (resolve_binary_path(&home), self.bundled_binary.clone()) {
            (Some(installed), Some(bundled)) => {
                let build_of = |program: &Path| build_number(self.asks_its_build(program));
                Ok(newer_core(installed, bundled, build_of).await)
            }
            (Some(only), None) | (None, Some(only)) => {
                log::info!(
                    "[local] using the only quiver.core there is, at {}",
                    only.display()
                );
                Ok(only)
            }
            (None, None) => Err(Error::Daemon(
                "no quiver.core binary: none self-installed and no bundled sidecar".into(),
            )),
        }
    }
}

#[async_trait]
impl StartsCore for LocalConfig {
    async fn start(&self) -> Result<Box<dyn CoreProcess>> {
        let program = self.program().await?;
        let host = self.host.host_arg(self.dev_home.is_some());
        let mut command = self.command(&program);
        command
            .env(STARTED_BY, self.started_by.to_string())
            .args(["daemon", "--host", &host])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let core = RunningCore::start(command)
            .map_err(|error| Error::Daemon(format!("spawn {}: {error}", program.display())))?;
        Ok(Box::new(core))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn one_core_alone_runs_without_being_asked() {
        let home = tempfile::tempdir().unwrap();
        let config = |bundled: Option<&str>| LocalConfig {
            dev_home: Some(home.path().into()),
            bundled_binary: bundled.map(Into::into),
            ..LocalConfig::new(None, None)
        };
        assert!(config(None).program().await.is_err());
        let bundled = config(Some("/bundled")).program().await.unwrap();
        assert_eq!(bundled, Path::new("/bundled"));

        let name = if cfg!(windows) {
            "quiver.exe"
        } else {
            "quiver"
        };
        let installed = home.path().join("self").join(name);
        std::fs::create_dir_all(installed.parent().unwrap()).unwrap();
        std::fs::write(&installed, "").unwrap();
        assert_eq!(config(None).program().await.unwrap(), installed);
        let neither_answers = config(Some("/bundled")).program().await.unwrap();
        assert_eq!(neither_answers, Path::new("/bundled"));
    }
}
