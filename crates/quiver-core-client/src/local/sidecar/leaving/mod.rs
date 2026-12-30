mod farewell;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::{sleep, timeout};

use self::farewell::Farewell;
use super::cores::{CoreSlot, HeldCore};
use super::hearing::{Heard, Overheard, Reply};
use super::LOOK_AGAIN;

const QUITS_WITHIN: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub(super) struct Leaving {
    core: CoreSlot,
    socket: Arc<Overheard>,
    farewell: Arc<Mutex<Farewell>>,
    asking: Arc<tokio::sync::Mutex<()>>,
}

impl Leaving {
    pub fn of(
        core: CoreSlot,
        socket: Arc<Overheard>,
    ) -> Self {
        Self {
            core,
            socket,
            farewell: Arc::new(Mutex::new(Farewell::begun_now())),
            asking: Arc::default(),
        }
    }

    pub fn begin(
        &self,
        core: HeldCore,
    ) {
        self.core.put(core);
        *self.farewell() = Farewell::begun_now();
    }

    pub fn kill(&self) {
        self.core.kill();
        *self.farewell() = Farewell::begun_now();
    }

    pub fn is_running(&self) -> bool {
        self.core.is_running()
    }

    pub async fn ask(&self) -> Option<Reply> {
        let _asking = self.asking.lock().await;
        if !self.is_request_due() {
            return None;
        }
        let Heard {
            reply: heard,
            starter,
        } = self.socket.health().await;
        if !self.is_request_due() {
            return None;
        }
        if !heard.is_from_somebody() || !self.core.may_be_asked(starter) {
            return Some(heard);
        }
        let reply = self.socket.request_shutdown().await;
        self.asked(reply);
        self.is_request_due().then_some(reply)
    }

    fn asked(
        &self,
        reply: Reply,
    ) {
        log::debug!("[local] asked quiver.core to shut down: {reply:?}");
        self.farewell().asked(reply);
        if reply != Reply::Good {
            return;
        }
        if self.core.phase().is_getting_ready() {
            return log::info!("[local] quiver.core shuts down once it has started");
        }
        log::info!("[local] quiver.core shuts down");
        self.core.close();
    }

    pub async fn finish(&self) {
        while self.core.is_running() {
            if self.ask().await.is_none() {
                self.socket.health().await;
            }
            self.look();
            self.kill_if_overdue();
            sleep(LOOK_AGAIN).await;
        }
    }

    pub async fn quit(&self) {
        let mut last = Reply::Silent;
        let telling = async {
            while self.core.is_running() {
                let Some(reply) = self.ask().await else {
                    return;
                };
                last = reply;
                sleep(LOOK_AGAIN).await;
            }
        };
        if timeout(QUITS_WITHIN, telling).await.is_ok() {
            return;
        }
        if !self.core.phase().hangs_with(last) {
            return log::warn!("[local] quiver.core is left running, it said {last:?}");
        }
        log::warn!("[local] quiver.core answers no more and is killed");
        self.kill();
    }

    fn look(&self) {
        let phase = self.core.phase();
        self.farewell().seen_in(phase);
    }

    fn is_request_due(&self) -> bool {
        self.look();
        let phase = self.core.phase();
        self.farewell().is_request_due(phase)
    }

    fn kill_if_overdue(&self) {
        if self.farewell().is_overdue() {
            log::warn!("[local] quiver.core did not end in time and is killed");
            self.kill();
        }
    }

    fn farewell(&self) -> MutexGuard<'_, Farewell> {
        self.farewell.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
