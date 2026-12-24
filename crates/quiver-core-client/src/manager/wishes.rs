use std::future::Future;

use tokio::sync::watch::Sender;

use super::newest::Newest;
use super::wish::Wish;

#[derive(Default)]
pub(super) struct Wishes {
    newest: Sender<Newest>,
}

impl Wishes {
    pub fn ask(
        &self,
        host: &str,
    ) -> Wish {
        let mut number = 0;
        self.newest.send_modify(|newest| number = newest.ask(host));
        Wish {
            number,
            newest: self.newest.subscribe(),
        }
    }

    pub fn answered(
        &self,
        wish: &Wish,
    ) {
        self.newest
            .send_modify(|newest| newest.answered(wish.number));
    }

    pub fn removed(
        &self,
        host: &str,
    ) {
        self.newest.send_modify(|newest| newest.removed(host));
    }

    pub fn close(&self) {
        self.newest.send_modify(Newest::close);
    }

    pub async fn while_open<T>(
        &self,
        work: impl Future<Output = T>,
    ) -> Option<T> {
        let mut newest = self.newest.subscribe();
        tokio::select! {
            biased;
            _ = newest.wait_for(Newest::is_closed) => None,
            done = work => Some(done),
        }
    }
}
