use std::sync::Arc;

use futures_util::future::join_all;
use quiver_state::collections::KnownMedia;
use quiver_state::domain::{CollectionListItem, CollectionMedia};
use quiver_state::queries::collection::fetch_collection_detail;
use quiver_state::queries::keys::followed_collections_key;
use quiver_state::queries::Query;

use crate::services::AppServices;

pub(super) struct MediaFeed {
    services: Arc<AppServices>,
    followed: Query<Vec<CollectionListItem>>,
    known: KnownMedia,
}

impl MediaFeed {
    pub(super) fn new(
        services: Arc<AppServices>,
        followed: Query<Vec<CollectionListItem>>,
    ) -> Self {
        Self {
            services,
            followed,
            known: KnownMedia::default(),
        }
    }

    pub(super) async fn follow(mut self) {
        let mut lists = self.followed.store().subscribe();
        let mut invalidations = self.services.queries.subscribe();
        loop {
            self.read_what_is_new().await;
            let changed = tokio::select! {
                changed = lists.changed() => changed,
                changed = invalidations.changed() => changed,
            };
            if changed.is_err() {
                break;
            }
        }
    }

    async fn read_what_is_new(&mut self) {
        let epoch = self.services.queries.epoch(&followed_collections_key());
        self.known.ask_again_since(epoch);
        self.complete_the_list();
        let list = self.followed.snapshot().data.unwrap_or_default();
        let next = self.known.not_asked(&list);
        self.known.note_asked(&next);
        let read = join_all(next.into_iter().map(|of| media_of(&self.services, of))).await;
        self.known.learn(read.into_iter().flatten());
        self.complete_the_list();
    }

    fn complete_the_list(&self) {
        let shown = self.followed.snapshot().data.unwrap_or_default();
        if self.known.completed(&shown) == shown {
            return;
        }
        self.followed.store().update(|state| {
            state.data = state.data.take().map(|list| self.known.completed(&list));
        });
        if let Some(list) = self.followed.snapshot().data {
            let key = followed_collections_key();
            self.services.queries.set_data(&key, &list);
        }
    }
}

async fn media_of(
    services: &AppServices,
    namespace: String,
) -> Option<(String, CollectionMedia)> {
    match fetch_collection_detail(services.api.as_ref(), &namespace).await {
        Ok(detail) => Some((namespace, detail.media)),
        Err(error) => {
            let reason = error.without_what_core_said();
            log::warn!("the pictures of a collection are unknown: {reason}");
            None
        }
    }
}
