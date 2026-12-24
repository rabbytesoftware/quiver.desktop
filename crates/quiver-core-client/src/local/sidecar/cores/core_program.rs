use std::process::Stdio;

use tokio::process::Command;

use super::running_core::RunningCore;
use super::{CoreProcess, StartsCore};
use crate::local::sidecar::home::{effective_home, resolve_binary_path};
use crate::local::LocalConfig;
use crate::{Error, Result};

const STARTED_BY: &str = "QUIVER_STARTED_BY";
#[cfg(windows)]
const NO_CONSOLE_WINDOW: u32 = 0x0800_0000;

impl StartsCore for LocalConfig {
    fn start(&self) -> Result<Box<dyn CoreProcess>> {
        let dev_home = self.dev_home.as_deref();
        let effective_home = effective_home(dev_home);
        let program = match resolve_binary_path(&effective_home) {
            Some(installed) => {
                log::info!(
                    "[local] using self-installed quiver.core at {}",
                    installed.display()
                );
                installed
            }
            None => self.bundled_binary.clone().ok_or_else(|| {
                Error::Daemon(
                    "no quiver.core binary: none self-installed and no bundled sidecar".into(),
                )
            })?,
        };

        let mut command = Command::new(&program);
        command
            .env(STARTED_BY, self.started_by.to_string())
            .args(["daemon", "--host", &self.host.host_arg(dev_home.is_some())])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        command.creation_flags(NO_CONSOLE_WINDOW);
        if let Some(home) = dev_home {
            command.env("QUIVER_HOME", home);
        }

        let core = RunningCore::start(command)
            .map_err(|error| Error::Daemon(format!("spawn {}: {error}", program.display())))?;
        Ok(Box::new(core))
    }
}
