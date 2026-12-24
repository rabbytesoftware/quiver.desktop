mod core_process;
mod core_program;
mod core_slot;
mod farewell;
mod hearing;
mod held_core;
mod home;
mod leaving;
mod phase;
mod process;
mod running_core;
mod starts_core;

use std::sync::Arc;
use std::time::Duration;

use tokio::time::sleep;

use super::config::LocalConfig;
use super::host::transport_for;
use crate::transport::Transport;
use crate::{Error, Result};
use core_slot::CoreSlot;
use hearing::{Overheard, Reply};
use held_core::HeldCore;
use leaving::Leaving;
use phase::Phase;
use process::health;
use starts_core::StartsCore;

const LOOK_AGAIN: Duration = Duration::from_millis(200);
const HEALTH_MAX_ATTEMPTS: u32 = 25;

#[derive(Clone)]
pub struct SidecarManager {
    program: Arc<dyn StartsCore>,
    transport: Arc<dyn Transport>,
    own: CoreSlot,
    leaving: Leaving,
}

impl SidecarManager {
    pub fn new(config: LocalConfig) -> Self {
        let transport = transport_for(&config.host);
        Self::starting(Arc::new(config), transport)
    }

    fn starting(
        program: Arc<dyn StartsCore>,
        transport: Arc<dyn Transport>,
    ) -> Self {
        let [own, left] = [CoreSlot::default(), CoreSlot::default()];
        let cores = [own.clone(), left.clone()];
        let transport: Arc<dyn Transport> = Arc::new(Overheard::by(cores, transport));
        Self {
            program,
            transport: Arc::clone(&transport),
            own,
            leaving: Leaving::of(left, transport),
        }
    }

    pub fn transport(&self) -> Arc<dyn Transport> {
        Arc::clone(&self.transport)
    }

    pub async fn ensure_running(&self) -> Result<()> {
        self.leaving.finish().await;
        if self.own.is_running() {
            let heard = self.hear_from_ours().await;
            if heard == Reply::Good {
                return Ok(());
            }
            self.give_up_ours(heard);
            self.leaving.finish().await;
        }
        if health(&*self.transport).await == Reply::Good {
            log::info!("[local] a quiver.core already answers, none is started");
            return Ok(());
        }
        let core = self.program.start()?;
        self.own.put(HeldCore::just_started(core));
        match self.hear_from_ours().await {
            Reply::Good => Ok(()),
            _ => Err(Error::Daemon(format!(
                "quiver.core did not answer in {HEALTH_MAX_ATTEMPTS} tries"
            ))),
        }
    }

    async fn hear_from_ours(&self) -> Reply {
        let mut heard = Reply::Silent;
        for _ in 0..HEALTH_MAX_ATTEMPTS {
            let reply = health(&*self.transport).await;
            if reply == Reply::Good || self.own.phase() == Phase::Closing {
                return reply;
            }
            heard = reply.unless_silent(heard);
            sleep(LOOK_AGAIN).await;
        }
        heard
    }

    fn give_up_ours(
        &self,
        heard: Reply,
    ) {
        let is_hung = self.own.phase().hangs_with(heard);
        self.let_go();
        if is_hung {
            log::warn!("[local] our quiver.core answers no more and is killed");
            self.leaving.kill();
        }
    }

    pub async fn reap(&self) {
        if !self.own.is_running() {
            return log::debug!("[local] no quiver.core of ours is running");
        }
        self.let_go();
        self.leaving.ask().await;
        let leaving = self.leaving.clone();
        tokio::spawn(async move { leaving.finish().await });
    }

    pub async fn quit(&self) {
        self.let_go();
        self.leaving.quit().await;
    }

    fn let_go(&self) {
        if let Some(core) = self.own.take_if_running() {
            self.leaving.begin(core);
        }
    }
}

#[cfg(test)]
pub(super) mod testing;
#[cfg(test)]
mod tests;
