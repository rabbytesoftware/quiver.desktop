use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::after_close::AfterClose;
use super::control::Control;
use super::opening::Opening;
use super::{is_blank, PlatformSource, IDLE_BEFORE_PASS, PASS_DEADLINE};
use crate::core_api::{CloseInfo, CoreApi, CoreApiExt, PinnedApi};
use crate::dto::search::{to_discovery_summary, DiscoveryJobDto};
use crate::namespace::encode_uri_component;
use crate::search::SearchAsk;
use crate::store::search::{SearchJob, SearchStore};

pub(super) struct Shared {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) store: SearchStore,
    pub(super) platform_source: Arc<dyn PlatformSource>,
    pub(super) control: Mutex<Control>,
}

impl Shared {
    pub(super) fn ctl(&self) -> MutexGuard<'_, Control> {
        self.control.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn ask(&self) -> SearchAsk {
        self.ctl().ask.clone()
    }

    pub(super) fn take_ask(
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

    pub(super) fn is_current(
        &self,
        generation: u64,
    ) -> bool {
        self.ctl().is_current(generation)
    }

    pub(super) fn tell_of_the_query(
        &self,
        generation: u64,
        change: impl FnOnce(&SearchStore),
    ) {
        let control = self.ctl();
        if !control.disposed && control.query_generation == generation {
            change(&self.store);
        }
    }

    pub(super) fn tell_of_the_pass(
        &self,
        generation: u64,
        change: impl FnOnce(&SearchStore),
    ) {
        let control = self.ctl();
        if control.is_current(generation) {
            change(&self.store);
        }
    }

    pub(super) async fn os_of(
        &self,
        pinned: &PinnedApi,
    ) -> Option<String> {
        let platform = self.platform_source.platform_of(pinned).await?;
        Some(format!("os={}", encode_uri_component(&platform)))
    }

    pub(super) fn arm(self: &Arc<Self>) {
        let (generation, blank) = {
            let mut c = self.ctl();
            c.clear_idle();
            (c.pass_generation, is_blank(&c.ask.words))
        };
        if blank {
            return;
        }
        let handle = tokio::spawn(self.clone().start_pass_when_idle(generation));
        self.ctl().idle = Some(handle.abort_handle());
    }

    async fn start_pass_when_idle(
        self: Arc<Self>,
        generation: u64,
    ) {
        tokio::time::sleep(IDLE_BEFORE_PASS).await;
        if self.is_current(generation) {
            self.start_pass(generation).await;
        }
    }

    pub(super) async fn start_pass(
        self: Arc<Self>,
        generation: u64,
    ) {
        let ask = self.ask();
        if is_blank(&ask.words) {
            return;
        }
        let started = self.ask_the_network(ask).await;
        let Some(started) = started else { return };
        let job = SearchJob {
            id: started.job_id.clone(),
            expires_at: started.expires_at,
        };
        self.tell_of_the_pass(generation, |store| store.begin_pass(job));

        let path = format!("/v0/search/discover/{}", started.job_id);
        let os = self.os_of(&self.api.pin().await).await;
        if !self.is_current(generation) {
            return;
        }
        self.connect(Opening {
            generation,
            path,
            os,
            reconnects: 0,
        });
    }

    fn connect(
        self: &Arc<Self>,
        opening: Opening,
    ) {
        let mut control = self.ctl();
        let id = control.next_socket;
        control.next_socket += 1;
        let handle = tokio::spawn(self.clone().run_socket(id, opening));
        control.socket = Some((id, handle.abort_handle()));
    }

    async fn run_socket(
        self: Arc<Self>,
        id: u64,
        opening: Opening,
    ) {
        let close = match self.api.open_stream(&opening.address()).await {
            Ok(stream) => self.read_until_closed(opening.generation, stream).await,
            Err(err) => {
                let reason = err.without_what_core_said();
                log::debug!("the search could not be followed: {reason}");
                None
            }
        };
        match self.leave(id, &opening, close.as_ref()) {
            AfterClose::Ignore => {}
            AfterClose::Fail => {
                self.tell_of_the_pass(opening.generation, SearchStore::settle_failed);
            }
            AfterClose::Reconnect => self.connect(opening.again()),
            AfterClose::Complete => self.complete(opening).await,
        }
    }

    fn leave(
        self: &Arc<Self>,
        id: u64,
        opening: &Opening,
        close: Option<&CloseInfo>,
    ) -> AfterClose {
        let mut control = self.ctl();
        if !control.reads(id, opening.generation) {
            return AfterClose::Ignore;
        }
        control.socket = None;
        let after = AfterClose::of(close, opening.reconnects);
        if after != AfterClose::Reconnect {
            control.clear_safety();
        } else if control.safety.is_none() {
            let deadline = self.clone().fail_when_it_takes_too_long(opening.generation);
            control.safety = Some(tokio::spawn(deadline).abort_handle());
        }
        after
    }

    async fn fail_when_it_takes_too_long(
        self: Arc<Self>,
        generation: u64,
    ) {
        tokio::time::sleep(PASS_DEADLINE).await;
        if self.is_current(generation) {
            self.ctl().stop_pass();
            self.tell_of_the_pass(generation, SearchStore::settle_failed);
        }
    }

    async fn complete(
        self: Arc<Self>,
        opening: Opening,
    ) {
        let job = self.api.get::<DiscoveryJobDto>(&opening.path).await;
        if !self.is_current(opening.generation) {
            return;
        }
        match job {
            Ok(job) => {
                let summary = to_discovery_summary(job);
                self.tell_of_the_pass(opening.generation, |store| store.end_pass(summary));
            }
            Err(err) => {
                let reason = err.without_what_core_said();
                log::debug!("the end of the search could not be read: {reason}");
            }
        }
        tokio::spawn(self.requery(opening.generation));
    }
}
