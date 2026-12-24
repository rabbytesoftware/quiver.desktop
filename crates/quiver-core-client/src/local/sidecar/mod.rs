mod home;
mod leaving;
mod process;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::process::Child;

use crate::transport::Transport;
use crate::{Error, Result};

use super::config::LocalConfig;
use home::{effective_home, resolve_binary_path};
use leaving::Leaving;
use process::{health_ok, kill, request_shutdown, spawn_supervisor, take_spawned};

const HEALTH_RETRY: Duration = Duration::from_millis(200);
const HEALTH_MAX_ATTEMPTS: u32 = 25;
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub struct SidecarManager {
    config: LocalConfig,
    child: Arc<Mutex<Option<Child>>>,
    leaving: Leaving,
}

impl SidecarManager {
    pub fn new(config: LocalConfig) -> Self {
        Self {
            config,
            child: Arc::default(),
            leaving: Leaving::default(),
        }
    }

    pub async fn ensure_running(
        &self,
        transport: &dyn Transport,
    ) -> Result<()> {
        self.leaving.finish(transport).await;
        if health_ok(transport).await {
            log::info!("[local] a daemon is already listening — not spawning another");
            return Ok(());
        }
        self.spawn().await?;
        self.wait_for_ready(transport).await
    }

    async fn spawn(&self) -> Result<()> {
        let dev_home = self.config.dev_home.as_deref();
        let effective_home = effective_home(dev_home);
        let program = match resolve_binary_path(&effective_home) {
            Some(installed) => {
                log::info!(
                    "[local] using self-installed quiver.core at {}",
                    installed.display()
                );
                installed
            }
            None => self.config.bundled_binary.clone().ok_or_else(|| {
                Error::Daemon(
                    "no quiver.core binary: none self-installed and no bundled sidecar".into(),
                )
            })?,
        };

        let mut command = tokio::process::Command::new(&program);
        command
            .args([
                "daemon",
                "--host",
                &self.config.host.host_arg(dev_home.is_some()),
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        #[cfg(windows)]
        command.creation_flags(0x0800_0000);
        if let Some(home) = dev_home {
            command.env("QUIVER_HOME", home);
        }

        let mut child = command
            .spawn()
            .map_err(|e| Error::Daemon(format!("spawn {}: {e}", program.display())))?;

        log::info!(
            "[local] spawned quiver.core (pid {})",
            child
                .id()
                .map_or_else(|| "?".to_string(), |p| p.to_string())
        );

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        if let Some(mut displaced) = take_spawned(&self.child) {
            kill(&mut displaced);
        }
        self.store(child);

        spawn_supervisor(Arc::clone(&self.child), stdout, stderr);
        Ok(())
    }

    fn store(
        &self,
        child: Child,
    ) {
        *self.child.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);
    }

    pub async fn reap(
        &self,
        transport: &dyn Transport,
    ) {
        let Some(mut child) = take_spawned(&self.child) else {
            log::debug!("[local] nothing to reap: this app did not spawn the local daemon");
            return;
        };
        match request_shutdown(transport, SHUTDOWN_TIMEOUT).await {
            true => log::info!("[local] asked quiver.core to shut down"),
            false => kill(&mut child),
        }
        self.leaving.watch(child);
    }

    async fn wait_for_ready(
        &self,
        transport: &dyn Transport,
    ) -> Result<()> {
        for _ in 0..HEALTH_MAX_ATTEMPTS {
            if health_ok(transport).await {
                return Ok(());
            }
            tokio::time::sleep(HEALTH_RETRY).await;
        }
        Err(Error::Daemon(format!(
            "quiver.core did not answer in {HEALTH_MAX_ATTEMPTS} tries"
        )))
    }
}

#[cfg(test)]
mod tests;
