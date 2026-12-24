use std::sync::Arc;

use tokio::sync::watch;

use super::progress::Progress;
use super::stage::Stage;
use super::LaterClick;

#[derive(Clone, Default)]
pub(in crate::arrow_details::invoke) struct LaterClicks {
    progress: Arc<watch::Sender<Progress>>,
}

impl LaterClicks {
    pub(super) fn note(
        &self,
        click: LaterClick,
    ) {
        self.progress
            .send_modify(|progress| progress.later = progress.later.max(click));
    }

    pub(super) fn try_join(&self) -> bool {
        self.progress.send_if_modified(|progress| {
            let joins = progress.can_be_joined();
            if joins {
                progress.later = LaterClick::None;
            }
            joins
        })
    }

    pub(in crate::arrow_details::invoke) fn mark_sent(&self) {
        self.progress
            .send_modify(|progress| progress.stage = Stage::Sent);
    }

    pub(in crate::arrow_details::invoke) fn try_give_up_after(
        &self,
        click: LaterClick,
    ) -> bool {
        self.progress.send_if_modified(|progress| {
            let gives_up = progress.is_over_after(click);
            if gives_up {
                progress.stage = Stage::GivenUp;
            }
            gives_up
        })
    }

    pub(in crate::arrow_details::invoke) async fn give_up_after_another(&self) {
        let mut changes = self.progress.subscribe();
        while !self.try_give_up_after(LaterClick::Another) {
            changes.changed().await.ok();
        }
    }
}
