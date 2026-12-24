use std::sync::{Arc, Mutex, PoisonError};

use quiver_state::core_api::CoreApi;
use quiver_state::search::SearchAsk;
use quiver_state::store::search_pass::SearchController;
use quiver_state::store::SearchStore;
use tokio::runtime::Handle;

use super::native_platform::NativePlatform;

pub struct SearchSession {
    pub store: SearchStore,
    controller: Mutex<SearchController>,
    api: Arc<dyn CoreApi>,
    handle: Handle,
}

impl SearchSession {
    pub(super) fn new(
        api: Arc<dyn CoreApi>,
        handle: Handle,
    ) -> Self {
        let store = SearchStore::default();
        let controller =
            SearchController::new(api.clone(), store.clone(), Arc::new(NativePlatform));
        Self {
            store,
            controller: Mutex::new(controller),
            api,
            handle,
        }
    }

    fn controller(&self) -> SearchController {
        self.controller
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn show(
        &self,
        ask: SearchAsk,
    ) {
        let _runtime = self.handle.enter();
        self.controller().set_query(ask, true);
    }

    pub fn request_submit(
        &self,
        query: &str,
    ) {
        self.store.request_submit(query);
    }

    pub fn take_submit(
        &self,
        query: &str,
    ) {
        if self.store.snapshot().submit_query.as_deref() != Some(query) {
            return;
        }
        self.store.clear_submit();
        let _runtime = self.handle.enter();
        self.controller().submit();
    }

    pub fn restart(
        &self,
        ask: SearchAsk,
    ) {
        let _runtime = self.handle.enter();
        self.controller().dispose();
        self.store.reset();
        let fresh = SearchController::new(
            self.api.clone(),
            self.store.clone(),
            Arc::new(NativePlatform),
        );
        *self
            .controller
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = fresh.clone();
        fresh.set_query(ask, true);
    }
}
