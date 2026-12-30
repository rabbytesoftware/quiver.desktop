use std::mem;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use quiver_state::core_api::CoreApi;
use quiver_state::queries::Host;
use quiver_state::search::SearchAsk;
use quiver_state::store::search_pass::SearchController;
use quiver_state::store::SearchStore;
use tokio::runtime::Handle;

use crate::services::AppServices;

type AskedOn = (String, SearchController);

pub struct SearchSession {
    pub store: SearchStore,
    asked: Mutex<AskedOn>,
    api: Arc<dyn CoreApi>,
    host: Host,
    handle: Handle,
}

impl SearchSession {
    pub fn new(
        services: &AppServices,
        handle: Handle,
    ) -> Self {
        let store = SearchStore::default();
        let (api, host) = (services.api.clone(), services.host.clone());
        Self {
            asked: Mutex::new((host.id(), SearchController::new(api.clone(), store.clone()))),
            store,
            api,
            host,
            handle,
        }
    }

    fn asked(&self) -> MutexGuard<'_, AskedOn> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn controller(&self) -> SearchController {
        let (_, controller) = &*self.asked();
        controller.clone()
    }

    fn begin_anew(&self) -> SearchController {
        let fresh = SearchController::new(self.api.clone(), self.store.clone());
        let begun = (self.host.id(), fresh.clone());
        let (_, left) = mem::replace(&mut *self.asked(), begun);
        left.dispose();
        fresh
    }

    fn controller_for_the_host(&self) -> SearchController {
        let (host, controller) = self.asked().clone();
        match host == self.host.id() {
            true => controller,
            false => self.begin_anew(),
        }
    }

    pub fn show(
        &self,
        ask: SearchAsk,
    ) {
        let _runtime = self.handle.enter();
        self.controller_for_the_host().set_query(ask, true);
    }

    pub fn let_go(&self) {
        self.controller().set_query(SearchAsk::default(), false);
    }

    pub fn cancel_pass(&self) {
        self.controller().cancel_pass();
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

    pub fn has_failed(&self) -> bool {
        self.store.store().read(|state| state.local_error)
    }

    pub fn restart(
        &self,
        ask: SearchAsk,
    ) {
        let _runtime = self.handle.enter();
        let fresh = self.begin_anew();
        self.store.reset();
        fresh.set_query(ask, true);
    }
}

impl Drop for SearchSession {
    fn drop(&mut self) {
        self.controller().dispose();
    }
}
