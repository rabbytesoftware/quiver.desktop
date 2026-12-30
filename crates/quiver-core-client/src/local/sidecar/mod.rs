mod cores;
mod hearing;
mod home;
mod leaving;
mod process;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::time::sleep;

use super::config::LocalConfig;
use super::host::transport_for;
use super::StarterId;
use crate::transport::Transport;
use crate::{Error, Result};
use cores::{CoreSlot, HeldCore, StartsCore};
use hearing::{Overheard, Phase, Reply, Starter};
use leaving::Leaving;

const LOOK_AGAIN: Duration = Duration::from_millis(200);
const HEALTH_MAX_ATTEMPTS: u32 = 25;

#[derive(Clone)]
pub struct SidecarManager {
    program: Arc<dyn StartsCore>,
    socket: Arc<Overheard>,
    own: CoreSlot,
    leaving: Leaving,
    has_one_to_end: Arc<AtomicBool>,
}

impl SidecarManager {
    pub fn new(config: LocalConfig) -> Self {
        let transport = transport_for(&config.host);
        let starter = config.started_by.clone();
        Self::starting(Arc::new(config), transport, starter)
    }

    fn starting(
        program: Arc<dyn StartsCore>,
        transport: Arc<dyn Transport>,
        starter: StarterId,
    ) -> Self {
        let has_one_to_end = starter.is_taken_over();
        let [own, left] = [CoreSlot::default(), CoreSlot::default()];
        let cores = [own.clone(), left.clone()];
        let socket = Arc::new(Overheard::by(cores, transport, starter));
        Self {
            program,
            socket: Arc::clone(&socket),
            own,
            leaving: Leaving::of(left, socket),
            has_one_to_end: Arc::new(AtomicBool::new(has_one_to_end)),
        }
    }

    pub fn transport(&self) -> Arc<dyn Transport> {
        Arc::clone(&self.socket) as Arc<dyn Transport>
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
        while !self.somebody_answers().await {
            let core = self.program.start().await?;
            self.has_one_to_end.store(true, Ordering::SeqCst);
            self.own.put(HeldCore::just_started(core));
            if self.hear_from_ours().await == Reply::Good {
                return Ok(());
            }
            self.make_sure_it_was_turned_away()?;
            log::info!("[local] another quiver.core still closes, ours is started after it");
            self.let_go();
            self.leaving.finish().await;
            sleep(LOOK_AGAIN).await;
        }
        log::info!("[local] a quiver.core already answers, none is started");
        Ok(())
    }

    fn make_sure_it_was_turned_away(&self) -> Result<()> {
        if self.own.phase() == Phase::TurnedAway {
            return Ok(());
        }
        Err(Error::Daemon(format!(
            "quiver.core did not answer in {HEALTH_MAX_ATTEMPTS} tries"
        )))
    }

    async fn somebody_answers(&self) -> bool {
        loop {
            let reply = self.socket.health().await.reply;
            if !reply.is_getting_ready() {
                return reply == Reply::Good;
            }
            sleep(LOOK_AGAIN).await;
        }
    }

    async fn hear_from_ours(&self) -> Reply {
        let mut heard = Reply::Silent;
        let mut tries = 0;
        while tries < HEALTH_MAX_ATTEMPTS {
            let reply = self.socket.health().await.reply;
            if reply == Reply::Good || self.own.phase().is_over() {
                return reply;
            }
            tries = match reply.is_getting_ready() {
                true => 0,
                false => tries + 1,
            };
            heard = reply.heard_or(heard);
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
        self.let_ours_go().await;
        if !self.leaving.is_running() {
            return log::debug!("[local] no quiver.core of ours is running");
        }
        self.leaving.ask().await;
        let leaving = self.leaving.clone();
        tokio::spawn(async move { leaving.finish().await });
    }

    pub async fn quit(&self) {
        self.let_ours_go().await;
        self.leaving.quit().await;
    }

    async fn let_ours_go(&self) {
        self.let_go();
        let has_one_to_end = self.has_one_to_end.load(Ordering::SeqCst);
        if self.leaving.is_running() || !has_one_to_end {
            return;
        }
        let heard = self.socket.health().await;
        if heard.starter == Starter::Ours {
            self.leaving.begin(HeldCore::successor(heard));
        }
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
