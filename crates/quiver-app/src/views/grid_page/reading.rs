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

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    #[tokio::test]
    async fn a_page_is_read_again_only_after_a_change_or_a_lost_connection() {
        let (queries, query) = (QueryClient::new(), Query::default());
        let key: QueryKey = vec!["page".into()];
        let reads = Cell::new(0);
        let fetch = || {
            reads.set(reads.get() + 1);
            std::future::ready(Ok(reads.get()))
        };
        let mut reading = Reading::new(queries.clone(), key.clone(), query.clone(), fetch);
        for (is_ready, is_changed, expected) in [
            (false, false, None),
            (true, false, Some(1)),
            (true, false, Some(1)),
            (true, true, Some(2)),
            (false, false, Some(2)),
            (true, false, Some(3)),
        ] {
            if is_changed {
                queries.invalidate(&key);
            }
            reading.follow(is_ready).await;
            assert_eq!(query.snapshot().data, expected);
        }
    }

    #[tokio::test]
    async fn what_another_page_wrote_for_the_same_key_is_taken_without_a_read() {
        let (queries, query) = (QueryClient::new(), Query::default());
        let key: QueryKey = vec!["page".into()];
        let fetch = || std::future::ready(Ok(1));
        let mut reading = Reading::new(queries.clone(), key.clone(), query.clone(), fetch);
        reading.follow(true).await;
        queries.set_data(&key, &7);
        reading.follow(true).await;
        assert_eq!(query.snapshot().data, Some(7));
    }
}
