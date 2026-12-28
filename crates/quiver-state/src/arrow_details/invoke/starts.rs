use std::sync::Arc;

use tokio::time::Instant;

use super::attempt::Attempt;
use super::leaving::{check_it_can_leave, still_there};
use super::{KeychainLimits, OwnRelease, StartAnswer, StartRequest};
use crate::arrow_details::banner::UNINSTALL;
use crate::arrow_details::tries::{Tried, Tries, TryEnd, Turn};
use crate::core_api::CoreApi;
use crate::domain::ArrowDetail;
use crate::extensions::{removal_answer, RemovalAnswer};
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
    tries: Tries,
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
        let Some(turn) = self.tries.begin(&request.host, &request.namespace, tried) else {
            return Ok(StartAnswer::UnderWay);
        };
        let turn = turn.shown_on(&request.shown_on);
        let answer = self.attempt(request, &turn).await;
        turn.end(TryEnd::of_start(&answer));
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
        let Some(turn) = self.tries.begin(host, namespace, Tried::Uninstall) else {
            return Ok(RemovalAnswer::UnderWay);
        };
        let answer = self.remove(host, namespace).await;
        turn.end(TryEnd::of_removal(&answer));
        answer
    }

    async fn leave(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<()> {
        let api = self.pinned_to(host).await?;
        self.leave_by(api, host, namespace).await
    }

    pub(super) async fn leave_by(
        &self,
        api: Arc<dyn CoreApi>,
        host: &str,
        namespace: &str,
    ) -> Result<()> {
        let Some(detail) = still_there(api.as_ref(), namespace).await? else {
            self.queries.invalidate(&arrow_detail_prefix());
            return Ok(());
        };
        check_it_can_leave(api.as_ref(), &self.host, &detail).await?;
        self.still_on(host)?;
        Mutations::new(api, self.queries.clone())
            .remove_arrow(namespace)
            .await?;
        self.queries.invalidate(&arrow_detail_prefix());
        Ok(())
    }

    pub async fn remove_from_library(
        &self,
        host: &str,
        namespace: &str,
    ) -> Result<()> {
        self.still_on(host)?;
        let Some(turn) = self.tries.begin(host, namespace, Tried::RemoveFromLibrary) else {
            return Ok(());
        };
        let answer = self.leave(host, namespace).await;
        turn.end(TryEnd::of_leaving(&answer));
        answer
    }
}

#[cfg(test)]
mod tests;
