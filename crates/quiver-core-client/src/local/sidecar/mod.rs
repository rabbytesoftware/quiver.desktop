mod core_process;
mod core_program;
mod core_slot;
mod home;
mod leaving;
mod process;
mod running_core;
mod starts_core;

use std::sync::Arc;
use std::time::Duration;

use tokio::time::sleep;

use super::config::LocalConfig;
use crate::transport::Transport;
use crate::{Error, Result};
use core_slot::CoreSlot;
use leaving::Leaving;
use process::{health_ok, request_shutdown};
use starts_core::StartsCore;

const HEALTH_RETRY: Duration = Duration::from_millis(200);
const HEALTH_MAX_ATTEMPTS: u32 = 25;
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Clone)]
pub struct SidecarManager {
    program: Arc<dyn StartsCore>,
    own: CoreSlot,
    leaving: Leaving,
}

impl SidecarManager {
    pub fn new(config: LocalConfig) -> Self {
        Self::starting(Arc::new(config))
    }

    fn starting(program: Arc<dyn StartsCore>) -> Self {
        Self {
            program,
            own: CoreSlot::default(),
            leaving: Leaving::default(),
        }
    }

    pub async fn ensure_running(
        &self,
        transport: &dyn Transport,
    ) -> Result<()> {
        self.leaving.finish().await;
        if self.is_answered(transport).await {
            return Ok(());
        }
        self.replace_own().await;
        self.own.put(self.program.start()?);
        self.wait_for_ready(transport).await
    }

    async fn is_answered(
        &self,
        transport: &dyn Transport,
    ) -> bool {
        if self.own.is_running() {
            return self.wait_for_ready(transport).await.is_ok();
        }
        let is_adopted = health_ok(transport).await;
        if is_adopted {
            log::info!("[local] a quiver.core already answers, none is started");
        }
        is_adopted
    }

    async fn replace_own(&self) {
        let Some(silent) = self.own.take() else {
            return;
        };
        log::warn!("[local] our quiver.core answers no more and is killed");
        self.leaving.begin(silent);
        self.leaving.kill();
        self.leaving.finish().await;
    }

    pub async fn reap(
        &self,
        transport: &dyn Transport,
    ) {
        let Some(core) = self.own.take() else {
            return log::debug!("[local] no quiver.core of ours is running");
        };
        self.leaving.begin(core);
        if request_shutdown(transport, SHUTDOWN_TIMEOUT).await {
            return log::info!("[local] asked quiver.core to shut down");
        }
        log::warn!("[local] quiver.core took no request to shut down and is killed");
        self.leaving.kill();
    }

    async fn wait_for_ready(
        &self,
        transport: &dyn Transport,
    ) -> Result<()> {
        for _ in 0..HEALTH_MAX_ATTEMPTS {
            if health_ok(transport).await {
                return Ok(());
            }
            sleep(HEALTH_RETRY).await;
        }
        Err(Error::Daemon(format!(
            "quiver.core did not answer in {HEALTH_MAX_ATTEMPTS} tries"
        )))
    }
}

#[cfg(test)]
mod tests;
