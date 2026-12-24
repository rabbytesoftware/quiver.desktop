use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::{sleep, timeout_at, Instant};

use super::core_process::CoreProcess;
use super::core_slot::CoreSlot;

const ENDS_WITHIN: Duration = Duration::from_secs(60);
const LOOK_AGAIN: Duration = Duration::from_millis(200);

#[derive(Clone, Default)]
pub(super) struct Leaving {
    core: CoreSlot,
    asked: Arc<Mutex<Option<Instant>>>,
}

impl Leaving {
    pub fn begin(
        &self,
        core: Box<dyn CoreProcess>,
    ) {
        self.core.put(core);
        *self.asked.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
    }

    pub fn kill(&self) {
        self.core.kill();
    }

    pub async fn finish(&self) {
        let asked = *self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(asked) = asked else {
            return;
        };
        if timeout_at(asked + ENDS_WITHIN, self.until_ended())
            .await
            .is_ok()
        {
            return;
        }
        log::warn!("[local] quiver.core did not end in {ENDS_WITHIN:?} and is killed");
        self.kill();
        self.until_ended().await;
    }

    async fn until_ended(&self) {
        while self.core.is_running() {
            sleep(LOOK_AGAIN).await;
        }
    }
}
