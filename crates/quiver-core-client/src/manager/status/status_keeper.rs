use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::said::Said;
use crate::types::{CoreStatus, EventSink};

pub(super) struct StatusKeeper {
    events: Arc<dyn EventSink>,
    said: Mutex<Said>,
}

impl StatusKeeper {
    pub fn new(events: Arc<dyn EventSink>) -> Self {
        let said = Said {
            turn: 0,
            status: CoreStatus::Disconnected,
        };
        Self {
            events,
            said: Mutex::new(said),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Said> {
        self.said.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn status(&self) -> CoreStatus {
        self.lock().status
    }

    pub fn next_turn(&self) -> u64 {
        let mut said = self.lock();
        said.turn += 1;
        said.turn
    }

    pub fn say(
        &self,
        turn: u64,
        status: CoreStatus,
    ) -> bool {
        let mut said = self.lock();
        if said.turn != turn {
            return false;
        }
        if said.status != status {
            said.status = status;
            self.events.emit_core_status(status);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::testing::RecordingEvents;

    #[test]
    fn a_status_is_told_once_and_only_by_the_one_whose_turn_it_is() {
        let events = Arc::new(RecordingEvents::default());
        let keeper = StatusKeeper::new(events.clone());
        let old = keeper.next_turn();
        assert!(keeper.say(old, CoreStatus::Ready));
        assert!(keeper.say(old, CoreStatus::Ready));
        let new = keeper.next_turn();
        assert!(!keeper.say(old, CoreStatus::Disconnected));
        assert_eq!(keeper.status(), CoreStatus::Ready);
        assert!(keeper.say(new, CoreStatus::Starting));
        assert_eq!(events.told(), ["Ready", "Starting"]);
    }
}
