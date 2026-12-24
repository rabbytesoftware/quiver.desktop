use std::future::Future;

use quiver_state::queries::keys::QueryKey;
use quiver_state::queries::{Query, QueryClient};
use serde::de::DeserializeOwned;
use serde::Serialize;

pub(super) struct Reading<T, F> {
    queries: QueryClient,
    key: QueryKey,
    query: Query<T>,
    fetch: F,
    read_at: Option<usize>,
}

impl<T, F, Fut> Reading<T, F>
where
    T: Clone + PartialEq + Serialize + DeserializeOwned + Send + Sync + 'static,
    F: Fn() -> Fut,
    Fut: Future<Output = quiver_state::Result<T>>,
{
    pub(super) fn new(
        queries: QueryClient,
        key: QueryKey,
        query: Query<T>,
        fetch: F,
    ) -> Self {
        Self {
            queries,
            key,
            query,
            fetch,
            read_at: None,
        }
    }

    pub(super) async fn follow(
        &mut self,
        is_ready: bool,
    ) {
        if !is_ready {
            self.read_at = None;
            return;
        }
        let epoch = Some(self.queries.epoch(&self.key));
        if self.read_at == epoch {
            return self.take_cached();
        }
        self.read_at = epoch;
        self.query.run((self.fetch)()).await;
        if let Some(data) = self.query.snapshot().data {
            self.queries.set_data(&self.key, &data);
        }
    }

    fn take_cached(&self) {
        let cached: Option<T> = self.queries.get_data(&self.key);
        if cached.is_none() || cached == self.query.snapshot().data {
            return;
        }
        self.query.store().update(|read| read.data = cached);
    }
}
