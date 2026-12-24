use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use gpui::{App, Global};
use quiver_state::search::SearchAsk;
use quiver_state::store::search_pass::{PlatformSource, SearchController};
use quiver_state::store::SearchStore;

use crate::model::app_model;

struct NativePlatform;

#[async_trait]
impl PlatformSource for NativePlatform {
    async fn platform(&self) -> String {
        quiver_platform::platform_key()
    }
}

pub struct SearchSession {
    pub store: SearchStore,
    controller: Mutex<SearchController>,
    api: Arc<dyn quiver_state::core_api::CoreApi>,
    handle: tokio::runtime::Handle,
}

struct GlobalSearch(Arc<SearchSession>);

impl Global for GlobalSearch {}
pub fn session(cx: &mut App) -> Arc<SearchSession> {
    if let Some(global) = cx.try_global::<GlobalSearch>() {
        return global.0.clone();
    }
    let (api, handle) = {
        let model = app_model(cx).read(cx);
        (model.services.api.clone(), model.handle().clone())
    };
    let store = SearchStore::default();
    let controller = SearchController::new(api.clone(), store.clone(), Arc::new(NativePlatform));
    let session = Arc::new(SearchSession {
        store,
        controller: Mutex::new(controller),
        api,
        handle,
    });
    cx.set_global(GlobalSearch(session.clone()));
    session
}

impl SearchSession {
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
