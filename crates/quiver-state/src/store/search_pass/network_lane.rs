use super::Shared;
use crate::core_api::{CloseInfo, CoreStream, Method, StreamEvent};
use crate::dto::search::{
    to_search_entry, DiscoverRequestDto, DiscoveryJobStartedDto, SearchResultDto,
};
use crate::search::SearchAsk;

impl Shared {
    pub(super) async fn ask_the_network(
        &self,
        ask: SearchAsk,
    ) -> Option<DiscoveryJobStartedDto> {
        let request = serde_json::to_value(DiscoverRequestDto {
            q: ask.words,
            extends: ask.extends,
            extension_type: None,
        })
        .ok()?;
        let answer = self
            .api
            .request(Method::Post, "/v0/search/discover", Some(request))
            .await
            .ok()?;
        serde_json::from_value(answer.data?).ok()
    }

    pub(super) async fn read_until_closed(
        &self,
        generation: u64,
        mut stream: Box<dyn CoreStream>,
    ) -> Option<CloseInfo> {
        loop {
            match stream.next().await {
                StreamEvent::Message(text) => self.receive(generation, &text),
                StreamEvent::Closed(info) => return info,
            }
        }
    }

    fn receive(
        &self,
        generation: u64,
        text: &str,
    ) {
        if !self.is_current(generation) {
            return;
        }
        let Ok(found) = serde_json::from_str::<SearchResultDto>(text) else {
            return;
        };
        self.store.record_marks(std::slice::from_ref(&found));
        self.store.receive(to_search_entry(found));
    }
}
