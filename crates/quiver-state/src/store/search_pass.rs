//! The search controller (`src/lib/core-store/search/pass.ts`): Lane A (the local index, asked as
//! soon as a query is committed) and Lane B (a provider discovery pass, started after stillness or
//! on Enter and streamed back), merged into the [`SearchStore`].

mod control;
mod local_lane;
mod network_lane;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use async_trait::async_trait;

use self::control::Control;
use super::search::{SearchJob, SearchStore};
use crate::core_api::{CloseInfo, CoreApi, CoreApiExt};
use crate::dto::search::{to_discovery_summary, DiscoveryJobDto};
use crate::namespace::encode_uri_component;
use crate::search::SearchAsk;

/// Stillness before a provider pass. Measured from the committed query -- spec 2.2.1.
pub const IDLE_BEFORE_PASS: Duration = Duration::from_millis(600);
/// How long a reconnected stream may take to close. The clean close frame is the completion
/// signal; this only bounds a pass whose stream broke abnormally and whose replay never reaches one.
pub const PASS_DEADLINE: Duration = Duration::from_millis(25_000);
/// A dropped stream is replayed by core, so one reconnect recovers it.
const MAX_RECONNECTS: u32 = 1;
/// Core's cap (`maxLimit`), not its default of 25. Spec 1.1.
pub const SEARCH_LIMIT: u32 = 100;

/// This machine's real `"os/arch"` key. Both lanes filter on the same platform, or the stream and
/// the re-query cover different sets.
#[async_trait]
pub trait PlatformSource: Send + Sync {
    async fn platform(&self) -> String;
}

/// Neither lane is ever called with a blank query -- core 400s on Lane A, and the mock trims first.
fn is_blank(q: &str) -> bool {
    q.trim().is_empty()
}

struct Shared {
    api: Arc<dyn CoreApi>,
    store: SearchStore,
    platform_source: Arc<dyn PlatformSource>,
    platform: tokio::sync::OnceCell<String>,
    control: Mutex<Control>,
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

impl Shared {
    fn ctl(&self) -> MutexGuard<'_, Control> {
        self.control.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ask(&self) -> SearchAsk {
        self.ctl().ask.clone()
    }

    fn take_ask(
        &self,
        next: &SearchAsk,
    ) -> Option<u64> {
        let mut control = self.ctl();
        if control.disposed || control.ask == *next {
            return None;
        }
        control.ask = next.clone();
        control.cancel_all();
        Some(control.query_generation)
    }

    fn is_current(
        &self,
        generation: u64,
    ) -> bool {
        self.ctl().is_current(generation)
    }

    fn query_is_current(
        &self,
        generation: u64,
    ) -> bool {
        let c = self.ctl();
        !c.disposed && c.query_generation == generation
    }

    async fn platform(&self) -> &str {
        self.platform
            .get_or_init(|| self.platform_source.platform())
            .await
    }

    fn arm(self: &Arc<Self>) {
        let (generation, blank) = {
            let mut c = self.ctl();
            c.clear_idle();
            (c.pass_generation, is_blank(&c.ask.words))
        };
        if blank {
            return;
        }
        let shared = self.clone();
        let handle = tokio::spawn(async move {
            tokio::time::sleep(IDLE_BEFORE_PASS).await;
            if shared.is_current(generation) {
                shared.start_pass(generation).await;
            }
        });
        self.ctl().idle = Some(handle.abort_handle());
    }

    async fn start_pass(
        self: Arc<Self>,
        generation: u64,
    ) {
        let ask = self.ask();
        if is_blank(&ask.words) {
            return;
        }
        let started = self.ask_the_network(ask).await;
        let Some(started) = started else { return };
        if !self.is_current(generation) {
            return;
        }
        self.store.begin_pass(SearchJob {
            id: started.job_id.clone(),
            expires_at: started.expires_at,
        });

        let path = format!("/v0/search/discover/{}", started.job_id);
        let os = encode_uri_component(self.platform().await);
        if !self.is_current(generation) {
            return;
        }
        self.connect(generation, path, os, 0);
    }

    fn connect(
        self: &Arc<Self>,
        generation: u64,
        path: String,
        os: String,
        reconnects: u32,
    ) {
        let mut c = self.ctl();
        let id = c.next_socket;
        c.next_socket += 1;
        let shared = self.clone();
        let handle = tokio::spawn(async move {
            shared
                .run_socket(generation, id, path, os, reconnects)
                .await
        });
        c.socket = Some((id, handle.abort_handle()));
    }

    async fn run_socket(
        self: Arc<Self>,
        generation: u64,
        id: u64,
        path: String,
        os: String,
        reconnects: u32,
    ) {
        let stream = self.api.open_stream(&format!("{path}?os={os}")).await;
        let close = match stream {
            Ok(stream) => self.read_until_closed(generation, stream).await,
            Err(_) => None,
        };
        self.on_close(generation, id, path, os, reconnects, close)
            .await;
    }

    async fn on_close(
        self: Arc<Self>,
        generation: u64,
        id: u64,
        path: String,
        os: String,
        reconnects: u32,
        info: Option<CloseInfo>,
    ) {
        enum Next {
            Ignore,
            Complete,
            Fail,
            Reconnect,
        }
        let next = {
            let mut c = self.ctl();
            if !c.is_current(generation) || c.socket.as_ref().map(|(i, _)| *i) != Some(id) {
                Next::Ignore
            } else if info
                .as_ref()
                .is_some_and(|i| i.code == 1000 && i.reason == "completed")
            {
                // The close frame is the end of the stream; the job summary is readable from then on.
                c.socket = None;
                if let Some(h) = c.safety.take() {
                    h.abort();
                }
                Next::Complete
            } else if reconnects >= MAX_RECONNECTS {
                c.socket = None;
                if let Some(h) = c.safety.take() {
                    h.abort();
                }
                Next::Fail
            } else {
                // Core replays everything the pass emitted, and `receive` dedups on the bare
                // namespace, so a reconnect is safe to repeat over what we hold.
                c.socket = None;
                if c.safety.is_none() {
                    let shared = self.clone();
                    let timer = tokio::spawn(async move {
                        tokio::time::sleep(PASS_DEADLINE).await;
                        if shared.ctl().is_current(generation) {
                            shared.ctl().stop_pass();
                            shared.store.settle_failed();
                        }
                    });
                    c.safety = Some(timer.abort_handle());
                }
                Next::Reconnect
            }
        };
        match next {
            Next::Ignore => {}
            Next::Fail => self.store.settle_failed(),
            Next::Reconnect => self.connect(generation, path, os, reconnects + 1),
            Next::Complete => {
                match self.api.get::<DiscoveryJobDto>(&path).await {
                    Ok(job) => {
                        if !self.is_current(generation) {
                            return;
                        }
                        self.store.end_pass(to_discovery_summary(job));
                    }
                    Err(_) => {
                        if !self.is_current(generation) {
                            return;
                        }
                    }
                }
                tokio::spawn(self.requery(generation));
            }
        }
    }
}
