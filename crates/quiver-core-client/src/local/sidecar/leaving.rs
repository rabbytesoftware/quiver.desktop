use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::process::Child;
use tokio::time::{sleep, timeout};

use super::process::{health_ok, kill, reap_when_exited, take_spawned};
use crate::transport::Transport;

const GONE_WITHIN: Duration = Duration::from_secs(10);
const LOOK_AGAIN: Duration = Duration::from_millis(200);

#[derive(Clone, Default)]
pub(super) struct Leaving {
    core: Arc<Mutex<Option<Child>>>,
}

impl Leaving {
    pub fn watch(
        &self,
        core: Child,
    ) {
        *self.lock() = Some(core);
        tokio::spawn(reap_when_exited(Arc::clone(&self.core)));
    }

    pub async fn finish(
        &self,
        transport: &dyn Transport,
    ) {
        if self.lock().is_none() {
            return;
        }
        let gone = timeout(GONE_WITHIN, self.until_gone(transport)).await;
        let stays = gone.is_err() && health_ok(transport).await;
        let Some(mut core) = take_spawned(&self.core) else {
            return;
        };
        if !stays {
            return;
        }
        log::warn!("[local] the last quiver.core did not leave in {GONE_WITHIN:?}");
        kill(&mut core);
        core.wait().await.ok();
    }

    async fn until_gone(
        &self,
        transport: &dyn Transport,
    ) {
        while self.is_running() || health_ok(transport).await {
            sleep(LOOK_AGAIN).await;
        }
    }

    fn is_running(&self) -> bool {
        let mut core = self.lock();
        core.as_mut()
            .is_some_and(|core| matches!(core.try_wait(), Ok(None)))
    }

    fn lock(&self) -> MutexGuard<'_, Option<Child>> {
        self.core.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(all(test, unix))]
mod tests;
