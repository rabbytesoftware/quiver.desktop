use std::sync::{Arc, Mutex, PoisonError};

use quiver_state::core_api::CoreApi;
use quiver_state::queries::Host;
use quiver_state::search::SearchAsk;
use quiver_state::store::search_pass::{HostPlatform, SearchController};
use quiver_state::store::SearchStore;
use tokio::runtime::Handle;

use crate::services::AppServices;

pub struct SearchSession {
    pub store: SearchStore,
    controller: Mutex<SearchController>,
    api: Arc<dyn CoreApi>,
    host: Host,
    handle: Handle,
}

fn controller_of(
    api: &Arc<dyn CoreApi>,
    store: &SearchStore,
    host: &Host,
) -> SearchController {
    let platform = HostPlatform::new(host.clone(), api.clone());
    SearchController::new(api.clone(), store.clone(), Arc::new(platform))
}

impl SearchSession {
    pub fn new(
        services: &AppServices,
        handle: Handle,
    ) -> Self {
        let store = SearchStore::default();
        let (api, host) = (services.api.clone(), services.host.clone());
        Self {
            controller: Mutex::new(controller_of(&api, &store, &host)),
            store,
            api,
            host,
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
        let fresh = controller_of(&self.api, &self.store, &self.host);
        *self
            .controller
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = fresh.clone();
        fresh.set_query(ask, true);
    }
}
