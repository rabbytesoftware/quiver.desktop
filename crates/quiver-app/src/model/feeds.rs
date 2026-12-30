use std::sync::Arc;

use quiver_state::console::{parse_versions, CoreVersions};
use quiver_state::core_api::CoreApiExt;
use quiver_state::domain::{ConnectionStatus, Home};
use quiver_state::observable::Store;
use quiver_state::queries::home_feed::HomeFeed;
use quiver_state::queries::Query;

use crate::services::AppServices;

pub fn start_home_feed(
    services: &Arc<AppServices>,
    home: Query<Home>,
) {
    let feed = HomeFeed {
        api: services.api.clone(),
        queries: services.queries.clone(),
        status: services.status.store().clone(),
        home,
    };
    services.handle().spawn(feed.follow());
}

pub fn start_versions_feed(
    services: &Arc<AppServices>,
    versions: Store<Option<CoreVersions>>,
) {
    let (api, queries) = (services.api.clone(), services.queries.clone());
    let status = services.status.store().clone();
    services.handle().spawn(async move {
        let mut changes = status.subscribe();
        let mut invalidations = queries.subscribe();
        loop {
            if status.snapshot() == ConnectionStatus::Ready {
                if let Ok(read) = api.get_json("/versions").await {
                    versions.set(parse_versions(&read));
                }
            } else {
                versions.set(None);
            }
            tokio::select! {
                changed = changes.changed() => if changed.is_err() { break },
                changed = invalidations.changed() => if changed.is_err() { break },
            }
        }
    });
}
