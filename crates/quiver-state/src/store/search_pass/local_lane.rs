use std::sync::Arc;

use super::{Shared, SEARCH_LIMIT};
use crate::core_api::CoreApiExt;
use crate::dto::search::{to_search_entry, SearchResultDto};
use crate::namespace::encode_uri_component;
use crate::search::SearchAsk;
use crate::Result;

impl Shared {
    async fn read_local(
        &self,
        ask: SearchAsk,
    ) -> Result<Vec<SearchResultDto>> {
        let words = encode_uri_component(&ask.words);
        let path = format!("/v0/search?q={words}&limit={SEARCH_LIMIT}");
        let found: Vec<SearchResultDto> = self.api.get(&path).await?;
        let Some(app) = ask.extends else {
            return Ok(found);
        };
        let is_of_the_app = |result: &SearchResultDto| {
            result
                .extends
                .as_ref()
                .is_some_and(|it| it.namespace == app)
        };
        Ok(found.into_iter().filter(is_of_the_app).collect())
    }

    pub(super) async fn run_local(
        self: Arc<Self>,
        generation: u64,
    ) {
        let Some(ask) = self.ask_of_the_query(generation) else {
            return;
        };
        let result = self.read_local(ask).await;
        self.tell_of_the_query(generation, |store| match result {
            Ok(found) => store.set_local(found.into_iter().map(to_search_entry).collect()),
            Err(_) => store.set_local_error(),
        });
    }

    pub(super) async fn requery(
        self: Arc<Self>,
        generation: u64,
    ) {
        let Some(ask) = self.ask_of_the_pass(generation) else {
            return;
        };
        let result = self.read_local(ask).await;
        self.tell_of_the_pass(generation, |store| match result {
            Ok(found) => store.settle(found.into_iter().map(to_search_entry).collect()),
            Err(_) => store.settle_failed(),
        });
    }
}
