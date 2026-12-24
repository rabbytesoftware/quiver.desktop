use tokio::sync::watch;

pub(in crate::arrow_details::invoke) struct LaterClicks {
    any: watch::Receiver<()>,
    end: watch::Receiver<()>,
}

impl LaterClicks {
    pub(super) fn new(
        any: watch::Receiver<()>,
        end: watch::Receiver<()>,
    ) -> Self {
        Self { any, end }
    }

    pub(in crate::arrow_details::invoke) async fn another(&self) {
        self.any.clone().changed().await.ok();
    }

    pub(in crate::arrow_details::invoke) fn has_end(&self) -> bool {
        self.end.has_changed().unwrap_or(true)
    }
}
