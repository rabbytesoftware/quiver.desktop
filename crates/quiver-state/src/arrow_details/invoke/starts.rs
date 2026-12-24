use std::sync::Arc;

use super::checks::{adds_to_library, parent_to_open};
use super::{StartAnswer, StartRequest};
use crate::arrow_details::banner::{Action, UNINSTALL};
use crate::arrow_details::variable_form::invalid_fields;
use crate::core_api::CoreApi;
use crate::domain::ArrowDetail;
use crate::extensions::{removal_answer, RemovalAnswer};
use crate::queries::arrow::fetch_arrow_detail;
use crate::queries::keys::arrow_detail_prefix;
use crate::queries::mutations::{Mutations, UpdateOutcome, Variables};
use crate::queries::{DownloadMutations, Host, QueryClient};
use crate::saved_settings::SavedSettings;
use crate::store::ArrowStore;
use crate::{Error, Result};

#[derive(Clone)]
pub struct Starts {
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) host: Host,
    pub(super) arrows: ArrowStore,
    pub(super) saved: SavedSettings,
    queries: QueryClient,
    pub(super) mutations: Mutations,
    downloads: DownloadMutations,
}

impl Starts {
    pub fn new(
        api: Arc<dyn CoreApi>,
        host: Host,
        arrows: ArrowStore,
        saved: SavedSettings,
        queries: QueryClient,
    ) -> Self {
        Self {
            mutations: Mutations::new(api.clone(), queries.clone()),
            downloads: DownloadMutations::new(api.clone(), host.clone()),
            api,
            host,
            arrows,
            saved,
            queries,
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

    async fn saved_values(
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

    async fn send(
        &self,
        host: &str,
        request: &StartRequest,
        variables: &Variables,
    ) -> Result<StartAnswer> {
        self.still_on(host)?;
        let namespace = &request.namespace;
        match &request.action {
            Action::AddToLibrary => {}
            Action::Update => {
                let outcome = self.mutations.update(namespace, variables).await?;
                if outcome == UpdateOutcome::Current {
                    return Ok(StartAnswer::UpToDate);
                }
            }
            Action::Switch { to } => {
                self.downloads.switch(namespace, to, variables).await?;
            }
            Action::Restart => self.restart(host, namespace, variables).await?,
            Action::Install | Action::Reinstall => {
                self.mutations.install(namespace, variables).await?;
            }
            Action::Start => self.mutations.execute_arrow(namespace, variables).await?,
            Action::Stop => self.mutations.stop(namespace, variables).await?,
            Action::Run(method) => {
                self.mutations.execute(namespace, method, variables).await?;
            }
        }
        Ok(StartAnswer::Sent)
    }

    fn accepted(
        &self,
        host: &str,
        request: &StartRequest,
    ) {
        self.saved.run_accepted(host, &request.namespace);
        let is_run = matches!(
            request.action,
            Action::Start | Action::Stop | Action::Restart | Action::Run(_)
        );
        if is_run {
            return;
        }
        self.queries.invalidate(&arrow_detail_prefix());
        self.arrows.refresh_catalog();
    }

    async fn values_to_end(
        &self,
        host: &str,
        detail: &ArrowDetail,
    ) -> Variables {
        self.saved_values(host, detail).await.unwrap_or_else(|err| {
            log::warn!("{}: ending without its values: {err}", detail.namespace);
            Variables::new()
        })
    }

    async fn values(
        &self,
        host: &str,
        action: &Action,
        detail: &ArrowDetail,
    ) -> Result<Variables> {
        match action {
            Action::AddToLibrary => Ok(Variables::new()),
            Action::Stop => Ok(self.values_to_end(host, detail).await),
            _ => self.saved_values(host, detail).await,
        }
    }

    async fn register(
        &self,
        request: &StartRequest,
        detail: &ArrowDetail,
    ) -> Result<()> {
        if detail.user_installed || !adds_to_library(&request.action) {
            return Ok(());
        }
        self.mutations.register_arrow(&request.namespace).await
    }

    pub async fn start(
        &self,
        request: &StartRequest,
    ) -> Result<StartAnswer> {
        let host = self.host.id();
        let detail = fetch_arrow_detail(self.api.as_ref(), &request.namespace).await?;
        if let Some(answer) = self.check(&host, request, &detail).await {
            return Ok(answer);
        }
        let mut variables = self.values(&host, &request.action, &detail).await?;
        let invalid = invalid_fields(&detail.variables, &variables);
        if !invalid.is_empty() && request.action != Action::Stop {
            return Ok(StartAnswer::FixValues(invalid));
        }
        variables.extend(request.variables.clone());
        self.still_on(&host)?;
        self.register(request, &detail).await?;
        let answer = self.send(&host, request, &variables).await;
        if let Some(parent) = answer
            .as_ref()
            .err()
            .and_then(|e| parent_to_open(e, &detail))
        {
            return Ok(parent);
        }
        let answer = answer?;
        self.accepted(&host, request);
        Ok(answer)
    }

    pub async fn uninstall(
        &self,
        namespace: &str,
    ) -> Result<RemovalAnswer> {
        let host = self.host.id();
        let detail = fetch_arrow_detail(self.api.as_ref(), namespace).await?;
        let variables = self.values_to_end(&host, &detail).await;
        self.still_on(&host)?;
        let answer = self
            .mutations
            .execute(namespace, UNINSTALL, &variables)
            .await;
        self.queries.invalidate(&arrow_detail_prefix());
        Ok(removal_answer(&self.arrows.entries(), answer))
    }
}

#[cfg(test)]
#[path = "starts_tests.rs"]
mod tests;
