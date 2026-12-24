mod core_process;
mod core_program;
mod core_slot;
mod farewell;
mod home;
mod leaving;
mod own_core;
mod phase;
mod process;
mod reply;
mod running_core;
mod starts_core;

use std::sync::Arc;
use std::time::Duration;

use tokio::time::sleep;

use super::config::LocalConfig;
use crate::transport::Transport;
use crate::{Error, Result};
use leaving::Leaving;
use own_core::OwnCore;
use phase::Phase;
use process::health;
use reply::Reply;
use starts_core::StartsCore;

const LOOK_AGAIN: Duration = Duration::from_millis(200);
const HEALTH_MAX_ATTEMPTS: u32 = 25;

#[derive(Clone)]
pub struct SidecarManager {
    program: Arc<dyn StartsCore>,
    own: OwnCore,
    leaving: Leaving,
}

impl SidecarManager {
    pub fn new(config: LocalConfig) -> Self {
        Self::starting(Arc::new(config))
    }

    fn starting(program: Arc<dyn StartsCore>) -> Self {
        Self {
            program,
            own: OwnCore::default(),
            leaving: Leaving::default(),
        }
    }

    pub async fn ensure_running(
        &self,
        transport: &dyn Transport,
    ) -> Result<()> {
        self.leaving.finish(transport).await;
        if self.own.is_running() && self.is_answered_by_ours(transport).await {
            return Ok(());
        }
        self.leaving.finish(transport).await;
        if health(transport).await == Reply::Good {
            log::info!("[local] a quiver.core already answers, none is started");
            return Ok(());
        }
        self.own.put(self.program.start()?);
        self.wait_for_ready(transport).await
    }

    async fn is_answered_by_ours(
        &self,
        transport: &dyn Transport,
    ) -> bool {
        let mut is_hung = true;
        for _ in 0..HEALTH_MAX_ATTEMPTS {
            let reply = health(transport).await;
            self.own.heard(reply);
            is_hung &= reply == Reply::Silent;
            if reply == Reply::Good {
                return true;
            }
            if self.own.phase() == Phase::Closing {
                break;
            }
            sleep(LOOK_AGAIN).await;
        }
        self.lets_go();
        if is_hung {
            log::warn!("[local] our quiver.core answers no more and is killed");
            self.leaving.kill();
        }
        false
    }

    pub async fn reap(
        &self,
        transport: Arc<dyn Transport>,
    ) {
        if !self.lets_go() {
            return log::debug!("[local] no quiver.core of ours is running");
        }
        self.leaving.ask(&*transport).await;
        let leaving = self.leaving.clone();
        tokio::spawn(async move { leaving.finish(&*transport).await });
    }

    pub async fn quit(
        &self,
        transport: &dyn Transport,
    ) {
        self.lets_go();
        self.leaving.quit(transport).await;
    }

    fn lets_go(&self) -> bool {
        let phase = self.own.phase();
        let Some(core) = self.own.take_if_running() else {
            return false;
        };
        self.leaving.begin(core, phase);
        true
    }

    async fn wait_for_ready(
        &self,
        transport: &dyn Transport,
    ) -> Result<()> {
        for _ in 0..HEALTH_MAX_ATTEMPTS {
            let reply = health(transport).await;
            self.own.heard(reply);
            if reply == Reply::Good {
                return Ok(());
            }
            sleep(LOOK_AGAIN).await;
        }
        Err(Error::Daemon(format!(
            "quiver.core did not answer in {HEALTH_MAX_ATTEMPTS} tries"
        )))
    }
}

#[cfg(test)]
pub(super) mod testing;
#[cfg(test)]
mod tests;
