use std::sync::Arc;

use tokio::time::Instant;

use super::attempt::Attempt;
use super::leaving::{check_it_can_leave, still_there};
use super::{KeychainLimits, OwnRelease, StartAnswer, StartRequest, StartsDeps};
use crate::arrow_details::banner::UNINSTALL;
use crate::arrow_details::tries::{Tried, Tries, Turn};
use crate::core_api::CoreApi;
use crate::domain::ArrowDetail;
use crate::downloads::DownloadStore;
use crate::extensions::{leaving_with, removal_answer, RemovalAnswer};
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
    pub(super) downloads: DownloadStore,
    pub(super) saved: SavedSettings,
    pub(super) queries: QueryClient,
    pub(super) release: Arc<dyn OwnRelease>,
    pub(super) limits: KeychainLimits,
    tries: Tries,
}

impl Starts {
    pub fn new(deps: StartsDeps) -> Self {
        Self {
            api: deps.api,
            host: deps.host,
            arrows: deps.arrows,
            downloads: deps.downloads,
            saved: deps.saved,
            queries: deps.queries,
            release: deps.release,
            limits: deps.limits,
            tries: Tries::default(),
        }
    }

    pub fn tries(&self) -> &Tries {
        &self.tries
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
                let reason = err.without_what_core_said();
                log::warn!("{namespace}: ending without its values: {reason}");
                Variables::new()
            })
    }

    pub(super) fn read_library_again(&self) {
        self.queries.invalidate(&arrow_detail_prefix());
        self.arrows.refresh_catalog();
    }

    async fn attempt(
        &self,
        request: &StartRequest,
        turn: &Turn,
    ) -> Result<StartAnswer> {
        let api = self.pinned_to(&request.host).await?;
        Attempt::new(self, request, turn, api).run().await
    }

    pub async fn start(
        &self,
        request: &StartRequest,
    ) -> Result<StartAnswer> {
        self.still_on(&request.host)?;
        let tried = Tried::Action(request.action.clone());
        let Some(turn) = self.tries.begin(&request.host, &request.namespace, &tried) else {
            return Ok(StartAnswer::UnderWay);
        };
        let answer = self.attempt(request, &turn).await;
        if answer.is_err() && turn.later.is_replaced() {
            return Err(Error::Replaced {
                namespace: request.namespace.clone(),
            });
        }
        answer
    }

    pub async fn has_left(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<bool> {
        let api = self.pinned_to(host).await?;
        let found = still_there(api.as_ref(), namespace).await?;
        Ok(found.is_none())
    }

    async fn remove(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<RemovalAnswer> {
        let api = self.pinned_to(host).await?;
        let Some(detail) = still_there(api.as_ref(), namespace).await? else {
            self.queries.invalidate(&arrow_detail_prefix());
            return Ok(RemovalAnswer::Gone);
        };
        if Tried::Uninstall.is_running_in(&detail) {
            return Ok(RemovalAnswer::UnderWay);
        }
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
        self.still_on(host)?;
        let Some(_turn) = self.tries.begin(host, namespace, &Tried::Uninstall) else {
            return Ok(RemovalAnswer::UnderWay);
        };
        self.remove(host, namespace).await
    }

    async fn leave(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<()> {
        let api = self.pinned_to(host).await?;
        if self.that_can_leave(&api, host, namespace).await?.is_none() {
            return Ok(());
        }
        let extensions = leaving_with(&self.arrows.entries(), namespace);
        self.take_out(Arc::clone(&api), namespace).await?;
        for extension in extensions {
            if let Err(err) = self.leave_with_its_app(&api, host, &extension).await {
                let reason = err.without_what_core_said();
                log::warn!("{extension} stays in the library though its app left: {reason}");
            }
        }
        Ok(())
    }

    async fn leave_with_its_app(
        &self,
        api: &Arc<dyn CoreApi>,
        host: &str,
        extension: &str,
    ) -> Result<()> {
        match self.that_can_leave(api, host, extension).await? {
            Some(_) => self.take_out(Arc::clone(api), extension).await,
            None => Ok(()),
        }
    }

    async fn that_can_leave(
        &self,
        api: &Arc<dyn CoreApi>,
        host: &str,
        namespace: &str,
    ) -> Result<Option<ArrowDetail>> {
        let Some(detail) = still_there(api.as_ref(), namespace).await? else {
            self.queries.invalidate(&arrow_detail_prefix());
            return Ok(None);
        };
        check_it_can_leave(&detail)?;
        self.still_on(host)?;
        Ok(Some(detail))
    }

    async fn take_out(
        &self,
        api: Arc<dyn CoreApi>,
        namespace: &str,
    ) -> Result<()> {
        Mutations::new(api, self.queries.clone())
            .remove_arrow(namespace)
            .await?;
        self.queries.invalidate(&arrow_detail_prefix());
        Ok(())
    }

    pub(super) async fn take_back(
        &self,
        api: Arc<dyn CoreApi>,
        host: &str,
        namespace: &str,
    ) -> Result<()> {
        let Some(added) = self.that_can_leave(&api, host, namespace).await? else {
            return Ok(());
        };
        self.saved.keep_when_taken_back(host, &added.namespace);
        let taken = self.take_out(api, namespace).await;
        if taken.is_err() {
            self.saved.was_not_taken_back(host, &added.namespace);
        }
        taken
    }

    pub async fn remove_from_library(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<()> {
        self.still_on(host)?;
        let Some(_turn) = self.tries.begin(host, namespace, &Tried::RemoveFromLibrary) else {
            return Ok(());
        };
        self.leave(host, namespace).await
    }
}

#[cfg(test)]
mod tests;
