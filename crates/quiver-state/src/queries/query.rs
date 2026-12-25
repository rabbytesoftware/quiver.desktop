use std::future::Future;

use crate::observable::Store;

/// What a view renders for one read: the last data (kept while a refetch runs), the last error,
/// and whether a fetch is in flight. `data == None && loading` is the first load.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryState<T> {
    pub data: Option<T>,
    pub error: Option<String>,
    pub loading: bool,
}

impl<T> Default for QueryState<T> {
    fn default() -> Self {
        Self {
            data: None,
            error: None,
            loading: false,
        }
    }
}

pub struct Query<T> {
    state: Store<QueryState<T>>,
}

impl<T> Clone for Query<T> {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
        }
    }
}

impl<T> Default for Query<T> {
    fn default() -> Self {
        Self {
            state: Store::default(),
        }
    }
}

impl<T: Clone + PartialEq> Query<T> {
    pub fn store(&self) -> &Store<QueryState<T>> {
        &self.state
    }

    pub fn snapshot(&self) -> QueryState<T> {
        self.state.snapshot()
    }

    pub async fn run<F>(
        &self,
        fetch: F,
    ) where
        F: Future<Output = crate::Result<T>>,
    {
        let before = self.state.snapshot();
        let is_first = before.data.is_none();
        let start = |read: &mut QueryState<T>| {
            read.loading = true;
            read.error = None;
        };
        match is_first {
            true => self.state.update(start),
            false => self.state.update_quiet(start),
        }
        self.settle(fetch.await);
        if is_first || self.differs_from(&before) {
            self.state.notify();
        }
    }

    pub async fn run_unseen<F>(
        &self,
        fetch: F,
    ) where
        F: Future<Output = crate::Result<T>>,
    {
        let before = self.state.snapshot();
        self.settle(fetch.await);
        if self.differs_from(&before) {
            self.state.notify();
        }
    }

    fn settle(
        &self,
        result: crate::Result<T>,
    ) {
        self.state.update_quiet(|read| {
            read.loading = false;
            match result {
                Ok(data) => (read.data, read.error) = (Some(data), None),
                Err(error) => read.error = Some(error.to_string()),
            }
        });
    }

    fn differs_from(
        &self,
        before: &QueryState<T>,
    ) -> bool {
        self.state.read(|read| read != before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    #[tokio::test]
    async fn publishes_data_then_keeps_it_through_a_failing_refetch() {
        let q: Query<u32> = Query::default();
        q.run(async { Ok(1) }).await;
        assert_eq!(
            q.snapshot(),
            QueryState {
                data: Some(1),
                error: None,
                loading: false
            }
        );
        q.run(async { Err(Error::Backend("boom".into())) }).await;
        let s = q.snapshot();
        assert_eq!(
            (s.data, s.error.as_deref(), s.loading),
            (Some(1), Some("backend: boom"), false)
        );
    }

    #[tokio::test]
    async fn a_refetch_returning_the_same_data_wakes_nobody() {
        let q: Query<u32> = Query::default();
        q.run(async { Ok(1) }).await;
        let revision = q.store().revision();
        q.run(async { Ok(1) }).await;
        assert_eq!(q.store().revision(), revision);
        q.run(async { Ok(2) }).await;
        assert_eq!(q.store().revision(), revision + 1);
        q.run(async { Err(Error::Backend("boom".into())) }).await;
        assert_eq!(q.store().revision(), revision + 2);
        q.run(async { Err(Error::Backend("boom".into())) }).await;
        assert_eq!(q.store().revision(), revision + 2);
    }

    #[tokio::test]
    async fn the_first_load_publishes_even_when_it_fails_twice_the_same_way() {
        let q: Query<u32> = Query::default();
        q.run(async { Err(Error::Backend("boom".into())) }).await;
        let revision = q.store().revision();
        q.run(async { Err(Error::Backend("boom".into())) }).await;
        assert!(q.store().revision() > revision);
    }
}
