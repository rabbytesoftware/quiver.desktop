use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::{sleep, timeout};

use super::core_process::CoreProcess;
use super::core_slot::CoreSlot;
use super::farewell::Farewell;
use super::phase::Phase;
use super::process::request_shutdown;
use super::reply::Reply;
use super::LOOK_AGAIN;
use crate::transport::Transport;

const ENDS_WITHIN: Duration = Duration::from_secs(60);
const QUITS_WITHIN: Duration = Duration::from_secs(10);

#[derive(Clone, Default)]
pub(super) struct Leaving {
    core: CoreSlot,
    farewell: Arc<Mutex<Option<Farewell>>>,
    asking: Arc<tokio::sync::Mutex<()>>,
}

impl Leaving {
    pub fn begin(
        &self,
        core: Box<dyn CoreProcess>,
        phase: Phase,
    ) {
        self.core.put(core);
        self.now(Farewell::in_phase(phase));
    }

    pub fn kill(&self) {
        self.now(Farewell::in_phase(Phase::Closing));
        self.core.kill();
    }

    pub async fn ask(
        &self,
        transport: &dyn Transport,
    ) -> Option<Reply> {
        let _asking = self.asking.lock().await;
        let phase = self.phase_to_ask_in()?;
        let reply = request_shutdown(transport).await;
        log::debug!("[local] asked quiver.core to shut down: {reply:?}");
        if phase.asked_to_stop(reply) != Phase::Closing {
            return Some(reply);
        }
        log::info!("[local] quiver.core shuts down");
        self.now(Farewell::in_phase(Phase::Closing));
        None
    }

    pub async fn finish(
        &self,
        transport: &dyn Transport,
    ) {
        if let Some(phase) = self.phase_to_ask_in() {
            self.now(Farewell::in_phase(phase));
        }
        while self.core.is_running() {
            self.ask(transport).await;
            if self.is_overdue() {
                log::warn!("[local] quiver.core did not end in {ENDS_WITHIN:?} and is killed");
                self.kill();
            }
            sleep(LOOK_AGAIN).await;
        }
    }

    pub async fn quit(
        &self,
        transport: &dyn Transport,
    ) {
        let mut last = Reply::Silent;
        let telling = async {
            while self.core.is_running() {
                let Some(reply) = self.ask(transport).await else {
                    return;
                };
                last = reply;
                sleep(LOOK_AGAIN).await;
            }
        };
        if timeout(QUITS_WITHIN, telling).await.is_ok() {
            return;
        }
        if last != Reply::Silent {
            return log::warn!("[local] quiver.core is left running, it said {last:?}");
        }
        log::warn!("[local] quiver.core answers no more and is killed");
        self.kill();
    }

    fn phase_to_ask_in(&self) -> Option<Phase> {
        let phase = self.lock().map(|farewell| farewell.phase);
        phase.filter(|phase| *phase != Phase::Closing)
    }

    fn is_overdue(&self) -> bool {
        self.lock()
            .is_some_and(|farewell| farewell.since.elapsed() >= ENDS_WITHIN)
    }

    fn now(
        &self,
        farewell: Farewell,
    ) {
        *self.lock() = Some(farewell);
    }

    fn lock(&self) -> MutexGuard<'_, Option<Farewell>> {
        self.farewell.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
