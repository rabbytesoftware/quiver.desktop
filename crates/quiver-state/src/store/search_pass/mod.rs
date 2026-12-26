mod after_close;
mod control;
mod local_lane;
mod network_lane;
mod opening;
mod platform_source;
mod shared;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::search::SearchStore;
use crate::core_api::CoreApi;
use crate::search::SearchAsk;
use shared::Shared;

pub use platform_source::PlatformSource;

pub const IDLE_BEFORE_PASS: Duration = Duration::from_millis(600);
pub const PASS_DEADLINE: Duration = Duration::from_millis(25_000);
const MAX_RECONNECTS: u32 = 1;
pub const SEARCH_LIMIT: u32 = 100;

fn is_blank(q: &str) -> bool {
    q.trim().is_empty()
}

#[derive(Clone)]
pub struct SearchController {
    shared: Arc<Shared>,
}

impl SearchController {
    pub fn new(
        api: Arc<dyn CoreApi>,
        store: SearchStore,
        platform_source: Arc<dyn PlatformSource>,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                api,
                store,
                platform_source,
                platform: tokio::sync::OnceCell::new(),
                control: Mutex::default(),
            }),
        }
    }

    pub fn set_query(
        &self,
        next: impl Into<SearchAsk>,
        discover: bool,
    ) {
        let next = next.into();
        let Some(query_generation) = self.shared.take_ask(&next) else {
            return;
        };
        self.shared.store.set_query(next.clone());
        if is_blank(&next.words) {
            return;
        }
        let shared = self.shared.clone();
        tokio::spawn(async move { shared.run_local(query_generation).await });
        if discover {
            self.shared.arm();
        }
    }

    pub fn submit(&self) {
        let generation = {
            let mut c = self.shared.ctl();
            if c.disposed || is_blank(&c.ask.words) {
                return;
            }
            c.cancel_pass();
            c.pass_generation
        };
        let shared = self.shared.clone();
        tokio::spawn(async move { shared.start_pass(generation).await });
    }

    pub fn dispose(&self) {
        {
            let mut c = self.shared.ctl();
            c.cancel_all();
            c.disposed = true;
        }
        self.shared.store.clear();
    }
}
