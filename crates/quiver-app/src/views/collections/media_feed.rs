use std::sync::Arc;

use futures_util::future::join_all;
use quiver_state::collections::{give_media, AskedMedia};
use quiver_state::domain::{CollectionListItem, CollectionMedia};
use quiver_state::queries::collection::fetch_collection_detail;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::queries::Query;

use crate::services::AppServices;
use crate::views::grid_page::Feed;

pub(super) fn start_media_feed(
    services: &Arc<AppServices>,
    followed: Query<Vec<CollectionListItem>>,
) -> Feed {
    let (handle, services) = (services.handle().clone(), services.clone());
    Feed::from(handle.spawn(async move {
        let mut lists = followed.store().subscribe();
        let mut asked = AskedMedia::default();
        loop {
            asked.ask_again_since(services.queries.epoch(&followed_collections_key()));
            let list = followed.snapshot().data.unwrap_or_default();
            let read = read_media(&services, asked.next(&list)).await;
            keep(&services, &followed, &read);
            if lists.changed().await.is_err() {
                break;
            }
        }
    }))
}

async fn read_media(
    services: &AppServices,
    namespaces: Vec<String>,
) -> Vec<(String, CollectionMedia)> {
    let details = namespaces.into_iter().map(|namespace| async move {
        let detail = fetch_collection_detail(services.api.as_ref(), &namespace).await;
        let detail = detail.inspect_err(|error| {
            let reason = error.without_what_core_said();
            log::warn!("the pictures of a collection are unknown: {reason}");
        });
        Some((namespace, detail.ok()?.media))
    });
    join_all(details).await.into_iter().flatten().collect()
}

fn keep(
    services: &AppServices,
    followed: &Query<Vec<CollectionListItem>>,
    read: &[(String, CollectionMedia)],
) {
    if read.is_empty() {
        return;
    }
    let media_of = |namespace: &str| {
        let found = read.iter().find(|(of, _)| of == namespace);
        found.map(|(_, media)| media.clone())
    };
    followed.store().update(|state| {
        give_media(state.data.as_deref_mut().unwrap_or_default(), media_of);
    });
    if let Some(list) = followed.snapshot().data {
        let key = followed_collections_key();
        services.queries.set_data(&key, &list);
    }
}
