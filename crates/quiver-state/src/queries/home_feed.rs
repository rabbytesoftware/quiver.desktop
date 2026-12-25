use std::future::pending;
use std::sync::Arc;

use tokio::time::sleep;

use super::home::{fetch_home, refetch_interval};
use super::keys::home_key;
use super::{Query, QueryClient};
use crate::core_api::CoreApi;
use crate::domain::{ConnectionStatus, Home};
use crate::observable::Store;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Moment {
    status: u64,
    epoch: usize,
}

pub struct HomeFeed {
    pub api: Arc<dyn CoreApi>,
    pub queries: QueryClient,
    pub status: Store<ConnectionStatus>,
    pub home: Query<Home>,
}

impl HomeFeed {
    pub async fn follow(self) {
        let mut statuses = self.status.subscribe();
        let mut invalidations = self.queries.subscribe();
        let mut read_at = None;
        loop {
            let now = self.now();
            if read_at != now && now.is_some() {
                self.home.run(self.read()).await;
            }
            read_at = now;
            tokio::select! {
                () = self.until_the_next_read(now) => self.home.run_unseen(self.read()).await,
                changed = statuses.changed() => if changed.is_err() { break },
                changed = invalidations.changed() => if changed.is_err() { break },
            }
        }
    }

    fn now(&self) -> Option<Moment> {
        let moment = Moment {
            status: self.status.revision(),
            epoch: self.queries.epoch(&home_key()),
        };
        (self.status.snapshot() == ConnectionStatus::Ready).then_some(moment)
    }

    async fn read(&self) -> crate::Result<Home> {
        let shown = self.home.snapshot().data;
        fetch_home(self.api.as_ref(), shown).await
    }

    async fn until_the_next_read(
        &self,
        now: Option<Moment>,
    ) {
        let wait = refetch_interval(&self.home.snapshot());
        match wait.filter(|_| now.is_some()) {
            Some(wait) => sleep(wait).await,
            None => pending().await,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;
    use crate::core_api::{FakeCoreApi, Method};
    use crate::queries::QueryState;

    const HOME: &str = "/v0/home";
    const STAMP: &str = "2026-12-25T00:00:00Z";

    struct Rig {
        api: Arc<FakeCoreApi>,
        status: Store<ConnectionStatus>,
        home: Query<Home>,
    }

    fn follow(status: ConnectionStatus) -> Rig {
        let rig = Rig {
            api: Arc::new(FakeCoreApi::new()),
            status: Store::new(status),
            home: Query::default(),
        };
        let feed = HomeFeed {
            api: rig.api.clone(),
            queries: QueryClient::new(),
            status: rig.status.clone(),
            home: rig.home.clone(),
        };
        tokio::spawn(feed.follow());
        rig
    }

    fn shelf(
        stamp: Option<&str>,
        arrows: usize,
    ) -> Value {
        let arrows: Vec<Value> = (0..arrows)
            .map(|number| json!({"namespace": format!("n{number}"), "name": "n", "known": true}))
            .collect();
        json!({"id": "s", "title": "S", "refreshed_at": stamp, "arrows": arrows})
    }

    impl Rig {
        async fn until(
            &self,
            holds: impl Fn(&QueryState<Home>) -> bool,
        ) {
            let mut changes = self.home.store().subscribe();
            while !holds(&self.home.snapshot()) {
                changes.changed().await.unwrap();
            }
        }

        async fn until_filled(&self) {
            self.until(|read| {
                let home = read.data.iter();
                let mut shelves = home.flat_map(|home| &home.shelves);
                shelves.any(|shelf| !shelf.arrows.is_empty())
            })
            .await;
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_shelf_that_is_filled_later_appears_by_itself() {
        let unstamped = json!({"shelves": [shelf(None, 0)], "refreshing": false});
        for (code, first) in [(200, Some(unstamped)), (503, None), (500, None)] {
            let rig = follow(ConnectionStatus::Starting);
            match first {
                Some(answer) => rig.api.route(Method::Get, HOME, answer),
                None => rig.api.route_error(Method::Get, HOME, code, "not yet"),
            }
            rig.status.set(ConnectionStatus::Ready);
            rig.api.wait_calls(Method::Get, HOME, 2).await;
            let filled = json!({"shelves": [shelf(Some(STAMP), 2)]});
            rig.api.route(Method::Get, HOME, filled);
            rig.until_filled().await;
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_connection_that_came_back_unseen_is_read_again() {
        let rig = follow(ConnectionStatus::Ready);
        let bare = json!({"shelves": [shelf(Some(STAMP), 0)]});
        rig.api.route(Method::Get, HOME, bare);
        rig.until(|read| read.data.is_some()).await;
        let filled = json!({"shelves": [shelf(Some(STAMP), 2)]});
        rig.api.route(Method::Get, HOME, filled);
        rig.status.set(ConnectionStatus::Disconnected);
        rig.status.set(ConnectionStatus::Ready);
        rig.until_filled().await;
    }
}
