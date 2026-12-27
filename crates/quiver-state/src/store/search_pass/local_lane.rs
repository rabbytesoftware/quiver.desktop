use std::sync::Arc;

use super::{is_blank, Shared, SEARCH_LIMIT};
use crate::core_api::{CoreApiExt, PinnedApi};
use crate::dto::search::{to_search_entry, SearchResultDto};
use crate::namespace::encode_uri_component;
use crate::Result;

impl Shared {
    async fn local_path(
        &self,
        pinned: &PinnedApi,
    ) -> String {
        let os = self.os_of(pinned).await;
        let os = os.map(|os| format!("&{os}")).unwrap_or_default();
        let ask = self.ask();
        let words = encode_uri_component(&ask.words);
        let extends = ask
            .extends
            .map(|app| format!("&extends={}", encode_uri_component(&app)))
            .unwrap_or_default();
        format!("/v0/search?q={words}&limit={SEARCH_LIMIT}{os}{extends}")
    }

    async fn read_local(&self) -> Result<Vec<SearchResultDto>> {
        let pinned = self.api.pin().await;
        let path = self.local_path(&pinned).await;
        pinned.api.get(&path).await
    }

    pub(super) async fn run_local(
        self: Arc<Self>,
        generation: u64,
    ) {
        if is_blank(&self.ask().words) {
            return;
        }
        let result = self.read_local().await;
        if !self.query_is_current(generation) {
            return;
        }
        match result {
            Ok(found) => {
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
        let result = self.read_local().await;
        if !self.is_current(generation) {
            return;
        }
        match result {
            Ok(found) => {
                self.store
                    .settle(found.into_iter().map(to_search_entry).collect());
            }
            Err(_) => self.store.settle_failed(),
        }
    }
}
