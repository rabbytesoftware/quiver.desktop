use std::sync::Arc;

use futures_util::FutureExt as _;
use tokio::sync::Notify;

use super::standing::Standing;
use super::status_keeper::StatusKeeper;
use super::TickSource;
use crate::remote::is_well;
use crate::self_announce::SelfAnnounce;
use crate::transport::Transport;
use crate::types::CoreStatus;

pub(super) struct Watch {
    pub transport: Arc<dyn Transport>,
    pub announce: Option<Arc<dyn SelfAnnounce>>,
    pub keeper: Arc<StatusKeeper>,
    pub turn: u64,
    pub doubt: Arc<Notify>,
    pub ticks: TickSource,
}

impl Watch {
    pub async fn follow(
        self,
        status: CoreStatus,
    ) {
        let mut standing = Standing::after(status);
        while self.has_a_reason_to_look(&mut standing).await {
            let before = standing.status();
            self.drop_older_hints();
            standing.has_seen(is_well(self.transport.as_ref()).await);
            let now = standing.status();
            if !self.keeper.say(self.turn, now) {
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
    ) -> bool {
        let mut ticks = (self.ticks)();
        loop {
            let takes_a_hint = standing.takes_a_hint();
            let tick = tokio::select! {
                () = self.doubt.notified(), if takes_a_hint => return true,
                tick = ticks.next() => tick,
            };
            let Some(tick) = tick else {
                return false;
            };
            if standing.is_due(tick) {
                return true;
            }
        }
    }

    fn drop_older_hints(&self) {
        let _dropped = self.doubt.notified().now_or_never();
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
