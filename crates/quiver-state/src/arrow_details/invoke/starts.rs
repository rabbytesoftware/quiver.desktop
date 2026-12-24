use std::sync::Arc;

use super::attempt::Attempt;
use super::{OwnRelease, StartAnswer, StartRequest};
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
}

impl Starts {
    pub fn new(
        api: Arc<dyn CoreApi>,
        host: Host,
        arrows: ArrowStore,
        saved: SavedSettings,
        queries: QueryClient,
        release: Arc<dyn OwnRelease>,
    ) -> Self {
        Self {
            api,
            host,
            arrows,
            saved,
            queries,
            release,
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

    pub(super) async fn saved_values(
        &self,
        host: &str,
        detail: &ArrowDetail,
    ) -> Result<Variables> {
        let (saved, host) = (self.saved.clone(), host.to_string());
        let (arrow, variables) = (detail.namespace.clone(), detail.variables.clone());
        tokio::task::spawn_blocking(move || saved.values_for_run(&host, &arrow, &variables))
            .await
            .map_err(|err| Error::Backend(err.to_string()))?
    }

    pub(super) async fn values_to_end(
        &self,
        host: &str,
        detail: &ArrowDetail,
    ) -> Variables {
        self.saved_values(host, detail).await.unwrap_or_else(|err| {
            log::warn!("{}: ending without its values: {err}", detail.namespace);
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
        let api = self.pinned_to(&request.host).await?;
        Attempt::new(self, request, api).run().await
    }

    pub async fn uninstall(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<RemovalAnswer> {
        let api = self.pinned_to(host).await?;
        let detail = fetch_arrow_detail(api.as_ref(), namespace).await?;
        let variables = self.values_to_end(host, &detail).await;
        self.still_on(host)?;
        let answer = Mutations::new(api, self.queries.clone())
            .execute(namespace, UNINSTALL, &variables)
            .await;
        self.queries.invalidate(&arrow_detail_prefix());
        Ok(removal_answer(&self.arrows.entries(), answer))
    }
}

#[cfg(test)]
#[path = "starts_tests/mod.rs"]
mod tests;
