use std::mem::discriminant;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::said::Said;
use crate::types::{CoreStatus, EventSink};
use crate::Error;

pub(super) struct StatusKeeper {
    events: Arc<dyn EventSink>,
    said: Mutex<Said>,
}

impl StatusKeeper {
    pub fn new(events: Arc<dyn EventSink>) -> Self {
        let said = Said {
            turn: 0,
            status: CoreStatus::Disconnected,
            settled: CoreStatus::Disconnected,
            reason: None,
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

    pub fn settled(&self) -> CoreStatus {
        self.lock().settled
    }

    pub fn reason(&self) -> Option<Error> {
        self.lock().reason.clone()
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
        reason: Option<Error>,
    ) -> bool {
        let mut said = self.lock();
        if said.turn != turn {
            return false;
        }
        let is_new = said.status != status || !are_alike(said.reason.as_ref(), reason.as_ref());
        said.status = status;
        if status != CoreStatus::Starting {
            said.settled = status;
        }
        said.reason = reason;
        if is_new {
            self.events.emit_core_status(status);
        }
        true
    }
}

fn are_alike(
    before: Option<&Error>,
    now: Option<&Error>,
) -> bool {
    before.map(discriminant) == now.map(discriminant)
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
        assert!(keeper.say(old, CoreStatus::Ready, None));
        assert!(keeper.say(old, CoreStatus::Ready, None));
        let new = keeper.next_turn();
        assert!(!keeper.say(old, CoreStatus::Disconnected, None));
        assert_eq!(keeper.status(), CoreStatus::Ready);
        assert!(keeper.say(new, CoreStatus::Starting, None));
        assert_eq!(events.told(), ["Ready", "Starting"]);
        assert_eq!(keeper.settled(), CoreStatus::Ready);
    }

    #[test]
    fn another_reason_is_told_and_the_same_one_is_not() {
        let events = Arc::new(RecordingEvents::default());
        let keeper = StatusKeeper::new(events.clone());
        let turn = keeper.next_turn();
        let down = |text: &str| Some(Error::Connect(text.into()));
        let moved = Some(Error::OnlyOverHttps {
            host: "h".into(),
            reason: Box::new(Error::Connect("refused".into())),
        });
        for reason in [down("refused"), down("reset"), moved.clone(), moved] {
            keeper.say(turn, CoreStatus::Disconnected, reason);
        }
        assert_eq!(events.told(), ["Disconnected", "Disconnected"]);
        assert!(matches!(keeper.reason(), Some(Error::OnlyOverHttps { host, .. }) if host == "h"));
        keeper.say(turn, CoreStatus::Ready, None);
        assert!(keeper.reason().is_none());
    }
}
