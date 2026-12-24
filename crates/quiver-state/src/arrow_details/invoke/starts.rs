use std::sync::Arc;

use futures_util::future::FutureExt;
use tokio::time::Instant;

use super::attempt::Attempt;
use super::clicks::Clicks;
use super::{KeychainLimits, OwnRelease, StartAnswer, StartRequest};
use crate::arrow_details::banner::UNINSTALL;
use crate::core_api::CoreApi;
use crate::domain::ArrowDetail;
use crate::extensions::{removal_answer, RemovalAnswer};
use crate::queries::arrow::fetch_arrow_detail;
use crate::queries::keys::arrow_detail_prefix;
use crate::queries::mutations::{Mutations, Variables};
use crate::queries::{Host, QueryClient};
use crate::saved_settings::SavedSettings;
use crate::store::ArrowStore;
use crate::{Error, Result};

#[derive(Clone)]
pub struct Starts {
    api: Arc<dyn CoreApi>,
    pub(super) host: Host,
    pub(super) arrows: ArrowStore,
    pub(super) saved: SavedSettings,
    pub(super) queries: QueryClient,
    pub(super) release: Arc<dyn OwnRelease>,
    pub(super) limits: KeychainLimits,
    clicks: Clicks,
}

impl Starts {
    pub fn new(
        api: Arc<dyn CoreApi>,
        host: Host,
        arrows: ArrowStore,
        saved: SavedSettings,
        queries: QueryClient,
        release: Arc<dyn OwnRelease>,
        limits: KeychainLimits,
    ) -> Self {
        Self {
            api,
            host,
            arrows,
            saved,
            queries,
            release,
            limits,
            clicks: Clicks::default(),
        }
    }

    pub(super) fn still_on(
        &self,
        host: &str,
    ) -> Result<()> {
        match self.host.id() == host {
            true => Ok(()),
            false => Err(Error::HostChanged),
        }
    }

    async fn pinned_to(
        &self,
        host: &str,
    ) -> Result<Arc<dyn CoreApi>> {
        self.still_on(host)?;
        let pinned = self.api.pin().await;
        match pinned.host == host {
            true => Ok(pinned.api),
            false => Err(Error::HostChanged),
        }
    }

    pub(super) async fn values_to_end(
        &self,
        host: &str,
        detail: &ArrowDetail,
        until: Instant,
    ) -> Variables {
        let namespace = &detail.namespace;
        self.saved
            .values_to_end(host, namespace, &detail.variables, until)
            .await
            .unwrap_or_else(|err| {
                log::warn!("{namespace}: ending without its values: {err}");
                Variables::new()
            })
    }

    pub(super) fn read_library_again(&self) {
        self.queries.invalidate(&arrow_detail_prefix());
        self.arrows.refresh_catalog();
    }

    pub async fn start(
        &self,
        request: &StartRequest,
    ) -> Result<StartAnswer> {
        let (starts, sent) = (self.clone(), request.clone());
        let begin = |later| {
            let answer = async move {
                let api = starts.pinned_to(&sent.host).await?;
                Attempt::new(&starts, &sent, api, later).run().await
            };
            answer.boxed()
        };
        self.clicks.begin_or_join_start(request, begin).await
    }

    async fn remove(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<RemovalAnswer> {
        let api = self.pinned_to(host).await?;
        let detail = fetch_arrow_detail(api.as_ref(), namespace).await?;
        let until = Instant::now() + self.limits.to_end;
        let variables = self.values_to_end(host, &detail, until).await;
        self.still_on(host)?;
        let answer = Mutations::new(api, self.queries.clone())
            .execute(namespace, UNINSTALL, &variables)
            .await;
        self.queries.invalidate(&arrow_detail_prefix());
        Ok(removal_answer(&self.arrows.entries(), answer))
    }

    pub async fn uninstall(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<RemovalAnswer> {
        let (starts, on, arrow) = (self.clone(), host.to_string(), namespace.to_string());
        let begin = || async move { starts.remove(&on, &arrow).await }.boxed();
        self.clicks
            .begin_or_join_removal(host, namespace, begin)
            .await
    }
}

#[cfg(test)]
#[path = "starts_tests/mod.rs"]
mod tests;
