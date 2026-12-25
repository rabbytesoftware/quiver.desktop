mod fired;

use std::sync::Arc;

use fired::Fired;

#[derive(Clone, Default)]
pub struct Signals {
    fired: Arc<Fired>,
}

impl Signals {
    pub fn raise(
        &self,
        name: &str,
    ) {
        if let Ok(mut fired) = self.fired.names.lock() {
            fired.insert(name.to_string());
        }
        self.fired.changed.notify_waiters();
    }

    pub fn has(
        &self,
        name: &str,
    ) -> bool {
        self.fired
            .names
            .lock()
            .map(|f| f.contains(name))
            .unwrap_or(false)
    }

    pub async fn wait(
        &self,
        name: &str,
    ) {
        loop {
            let notified = self.fired.changed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.has(name) {
                return;
            }
            notified.await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_signal_raised_before_waiting_returns_at_once() {
        let s = Signals::default();
        s.raise("ready");
        s.wait("ready").await;
    }

    #[tokio::test]
    async fn waiting_wakes_on_a_later_raise() {
        let s = Signals::default();
        let waiter = tokio::spawn({
            let s = s.clone();
            async move { s.wait("go").await }
        });
        s.raise("other");
        s.raise("go");
        waiter.await.unwrap();
    }
}
