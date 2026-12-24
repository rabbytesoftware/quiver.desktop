use std::sync::Arc;

use super::{is_blank, Shared, SEARCH_LIMIT};
use crate::core_api::CoreApiExt;
use crate::dto::search::{to_search_entry, SearchResultDto};
use crate::namespace::encode_uri_component;

impl Shared {
    async fn local_path(&self) -> String {
        let os = encode_uri_component(self.platform().await);
        let ask = self.ask();
        let words = encode_uri_component(&ask.words);
        let extends = ask
            .extends
            .map(|app| format!("&extends={}", encode_uri_component(&app)))
            .unwrap_or_default();
        format!("/v0/search?q={words}&limit={SEARCH_LIMIT}&os={os}{extends}")
    }

    pub(super) async fn run_local(
        self: Arc<Self>,
        generation: u64,
    ) {
        if is_blank(&self.ask().words) {
            return;
        }
        let path = self.local_path().await;
        let result = self.api.get::<Vec<SearchResultDto>>(&path).await;
        if !self.query_is_current(generation) {
            return;
        }
        match result {
            Ok(found) => {
                self.store.record_marks(&found);
                self.store
                    .set_local(found.into_iter().map(to_search_entry).collect());
            }
            Err(_) => self.store.set_local_error(),
        }
    }

    pub(super) async fn requery(
        self: Arc<Self>,
        generation: u64,
    ) {
        let path = self.local_path().await;
        let result = self.api.get::<Vec<SearchResultDto>>(&path).await;
        if !self.is_current(generation) {
            return;
        }
        match result {
            Ok(found) => {
                self.store.record_marks(&found);
                self.store
                    .settle(found.into_iter().map(to_search_entry).collect());
            }
            Err(_) => self.store.settle_failed(),
        }
    }
}
