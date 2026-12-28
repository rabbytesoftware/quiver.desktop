use std::sync::Arc;

use super::{is_blank, Shared, SEARCH_LIMIT};
use crate::core_api::CoreApiExt;
use crate::dto::search::{to_search_entry, SearchResultDto};
use crate::namespace::encode_uri_component;
use crate::Result;

impl Shared {
    fn local_path(&self) -> String {
        let ask = self.ask();
        let words = encode_uri_component(&ask.words);
        let extends = ask
            .extends
            .map(|app| format!("&extends={}", encode_uri_component(&app)))
            .unwrap_or_default();
        format!("/v0/search?q={words}&limit={SEARCH_LIMIT}{extends}")
    }

    async fn read_local(&self) -> Result<Vec<SearchResultDto>> {
        self.api.get(&self.local_path()).await
    }

    pub(super) async fn run_local(
        self: Arc<Self>,
        generation: u64,
    ) {
        if is_blank(&self.ask().words) {
            return;
        }
        let result = self.read_local().await;
        self.tell_of_the_query(generation, |store| match result {
            Ok(found) => store.set_local(found.into_iter().map(to_search_entry).collect()),
            Err(_) => store.set_local_error(),
        });
    }

    pub(super) async fn requery(
        self: Arc<Self>,
        generation: u64,
    ) {
        let result = self.read_local().await;
        self.tell_of_the_pass(generation, |store| match result {
            Ok(found) => store.settle(found.into_iter().map(to_search_entry).collect()),
            Err(_) => store.settle_failed(),
        });
    }
}
