use std::sync::Arc;
use std::time::Duration;

use super::hints::Hints;
use super::standing::Standing;
use super::status_keeper::StatusKeeper;
use super::{TickSource, Ticks};
use crate::manager::Sight;
use crate::remote::look;
use crate::self_announce::SelfAnnounce;
use crate::transport::Transport;
use crate::types::CoreStatus;

const LONGEST_LOOK: Duration = Duration::from_secs(10);

pub(super) struct Watch {
    pub transport: Arc<dyn Transport>,
    pub announce: Option<Arc<dyn SelfAnnounce>>,
    pub keeper: Arc<StatusKeeper>,
    pub turn: u64,
    pub hints: Arc<Hints>,
    pub ticks: TickSource,
    pub sight: Sight,
}

impl Watch {
    pub async fn follow(
        self,
        status: CoreStatus,
    ) {
        let mut standing = Standing::after(status);
        let mut ticks = (self.ticks)();
        while self
            .has_a_reason_to_look(&mut standing, ticks.as_mut())
            .await
        {
            let before = standing.status();
            self.hints.drop_older();
            ticks.begin(LONGEST_LOOK);
            let looked = look(self.transport.as_ref()).await;
            if self.has_slept(ticks.as_ref()) {
                standing.has_slept();
            }
            standing.has_seen(looked.is_ok());
            let now = standing.status();
            let reason = looked.err().filter(|_| now == CoreStatus::Disconnected);
            if !self.keeper.say(self.turn, now, reason) {
                return;
            }
            if (before, now) == (CoreStatus::Disconnected, CoreStatus::Ready) {
                self.announce_again();
            }
        }
    }

    async fn has_a_reason_to_look(
        &self,
        standing: &mut Standing,
        ticks: &mut dyn Ticks,
    ) -> bool {
        let wait = standing.wait(self.hints.is_seen(&self.sight));
        let reason = tokio::select! {
            () = self.hints.come(), if standing.takes_a_hint() => Some(()),
            waited = ticks.wait(wait) => waited,
        };
        match self.has_slept(ticks) {
            true => standing.has_slept(),
            false => standing.was_awake(),
        }
        reason.is_some()
    }

    fn has_slept(
        &self,
        ticks: &dyn Ticks,
    ) -> bool {
        self.hints.take_woken() || ticks.has_slept()
    }

    fn announce_again(&self) {
        let Some(hook) = self.announce.clone() else {
            return;
        };
        let transport = Arc::clone(&self.transport);
        tokio::spawn(async move { hook.announce(transport).await });
    }
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
