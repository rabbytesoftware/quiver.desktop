use tokio::sync::watch;

use super::{FailedTry, Tried, Tries, TryFailure};

pub struct Turn {
    pub(super) tries: Tries,
    pub(super) host: String,
    pub(super) arrow: String,
    pub(super) tried: Tried,
    pub(super) last_click: watch::Receiver<Tried>,
}

impl Turn {
    pub fn is_last_click(&self) -> bool {
        *self.last_click.borrow() == self.tried.sends()
    }

    pub async fn is_replaced(&self) {
        let own = self.tried.sends();
        let mut last_click = self.last_click.clone();
        last_click.wait_for(|last| *last != own).await.ok();
    }

    pub fn end(
        self,
        failure: Option<TryFailure>,
    ) {
        let Some(failure) = failure else {
            return;
        };
        let failed = FailedTry {
            arrow: self.arrow.clone(),
            tried: self.tried.clone(),
            failure,
        };
        self.tries.keep(&self.host, failed);
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.tries.is_over(self);
    }
}
