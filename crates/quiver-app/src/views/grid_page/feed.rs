use std::future::Future;
use std::sync::Arc;

use quiver_state::core_api::CoreApi;
use quiver_state::domain::ConnectionStatus;
use quiver_state::queries::keys::QueryKey;
use quiver_state::queries::Query;
use serde::de::DeserializeOwned;
use serde::Serialize;

use super::reading::Reading;
use crate::services::AppServices;

pub struct Feed(tokio::task::JoinHandle<()>);

impl From<tokio::task::JoinHandle<()>> for Feed {
    fn from(task: tokio::task::JoinHandle<()>) -> Self {
        Self(task)
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub fn start_feed<T, F, Fut>(
    services: &Arc<AppServices>,
    query: Query<T>,
    key: QueryKey,
    fetch: F,
) -> Feed
where
    T: Clone + PartialEq + Serialize + DeserializeOwned + Send + Sync + 'static,
    F: Fn(Arc<dyn CoreApi>) -> Fut + Send + 'static,
    Fut: Future<Output = quiver_state::Result<T>> + Send + 'static,
{
    let (api, queries) = (services.api.clone(), services.queries.clone());
    let status = services.status.store().clone();
    let mut status_changes = status.subscribe();
    let mut invalidations = queries.subscribe();
    let mut reading = Reading::new(queries, key, query, move || fetch(api.clone()));
    Feed(services.handle().spawn(async move {
        loop {
            reading
                .follow(status.snapshot() == ConnectionStatus::Ready)
                .await;
            let changed = tokio::select! {
                changed = status_changes.changed() => changed,
                changed = invalidations.changed() => changed,
            };
            if changed.is_err() {
                break;
            }
        }
    }))
}
