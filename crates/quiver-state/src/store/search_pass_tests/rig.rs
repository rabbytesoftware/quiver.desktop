use super::STREAM;
use crate::core_api::{FakeCoreApi, FakeStreamHandle};
use crate::store::search::{SearchPhase, SearchStore};
use crate::store::search_pass::SearchController;

pub(super) struct Rig {
    pub(super) api: FakeCoreApi,
    pub(super) store: SearchStore,
    pub(super) controller: SearchController,
}

impl Rig {
    pub(super) async fn wait_for(
        &self,
        what: impl Fn(&crate::store::search::SearchState) -> bool,
    ) {
        let mut rx = self.store.store().subscribe();
        loop {
            if self.store.store().read(&what) {
                return;
            }
            rx.changed().await.unwrap();
        }
    }

    pub(super) async fn wait_phase(
        &self,
        phase: SearchPhase,
    ) {
        self.wait_for(|s| s.phase == phase).await;
    }

    pub(super) async fn start_pass(&self) -> FakeStreamHandle {
        self.controller.set_query("server", true);
        self.wait_phase(SearchPhase::Discovering).await;
        self.api.wait_stream(STREAM, 0).await
    }
}
