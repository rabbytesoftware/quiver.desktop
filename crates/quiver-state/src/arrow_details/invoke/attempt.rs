use std::sync::Arc;

use super::checks::{adds_to_library, parent_to_open};
use super::{StartAnswer, StartRequest, Starts};
use crate::arrow_details::banner::{Action, StepPreview};
use crate::arrow_details::tries::Tried;
use crate::arrow_details::variable_form::invalid_fields;
use crate::core_api::CoreApi;
use crate::domain::ArrowDetail;
use crate::queries::arrow::fetch_arrow_detail;
use crate::queries::mutations::{Mutations, UpdateOutcome, Variables};
use crate::queries::DownloadMutations;
use crate::Result;

pub(super) struct Attempt<'a> {
    pub(super) starts: &'a Starts,
    pub(super) request: &'a StartRequest,
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) mutations: Mutations,
    downloads: DownloadMutations,
}

fn run_that_reads(action: &Action) -> Option<Action> {
    match action {
        Action::Restart => Some(Action::Start),
        Action::Stop | Action::AddToLibrary | Action::Switch { .. } => None,
        run => Some(run.clone()),
    }
}

impl<'a> Attempt<'a> {
    pub(super) fn new(
        starts: &'a Starts,
        request: &'a StartRequest,
        api: Arc<dyn CoreApi>,
    ) -> Self {
        Self {
            starts,
            request,
            mutations: Mutations::new(api.clone(), starts.queries.clone()),
            downloads: DownloadMutations::new(api.clone(), starts.host.clone()),
            api,
        }
    }

    async fn values(
        &self,
        detail: &ArrowDetail,
    ) -> Result<Variables> {
        let host = &self.request.host;
        match self.request.action {
            Action::AddToLibrary => Ok(Variables::new()),
            Action::Stop => Ok(self.starts.values_to_end(host, detail).await),
            _ => self.starts.saved_values(host, detail).await,
        }
    }

    async fn register(
        &self,
        detail: &ArrowDetail,
    ) -> Result<()> {
        if detail.user_installed || !adds_to_library(&self.request.action) {
            return Ok(());
        }
        self.mutations.register_arrow(&self.request.namespace).await
    }

    async fn update(
        &self,
        variables: &Variables,
    ) -> Result<StartAnswer> {
        let namespace = &self.request.namespace;
        match self.mutations.update(namespace, variables).await? {
            UpdateOutcome::Started => Ok(StartAnswer::Sent),
            UpdateOutcome::Current => Ok(StartAnswer::UpToDate),
        }
    }

    async fn send(
        &self,
        variables: &Variables,
    ) -> Result<StartAnswer> {
        let (namespace, mutations) = (&self.request.namespace, &self.mutations);
        let sent = match &self.request.action {
            Action::Update => return self.update(variables).await,
            Action::AddToLibrary => Ok(()),
            Action::Switch { to } => self
                .downloads
                .switch(namespace, to, variables)
                .await
                .map(drop),
            Action::Restart => self.restart(variables).await,
            Action::Install | Action::Reinstall => mutations.install(namespace, variables).await,
            Action::Start => mutations.execute_arrow(namespace, variables).await,
            Action::Stop => mutations.stop(namespace, variables).await,
            Action::Run(method) => mutations.execute(namespace, method, variables).await,
        };
        sent.map(|()| StartAnswer::Sent)
    }

    fn use_up(
        &self,
        detail: &ArrowDetail,
    ) {
        let platform = self.starts.host.platform().unwrap_or_default();
        let read = run_that_reads(&self.request.action)
            .and_then(|run| StepPreview::of(detail, &platform, &run))
            .map(|preview| preview.variables)
            .unwrap_or_default();
        let request = self.request;
        self.starts
            .saved
            .run_accepted(&request.host, &request.namespace, &read);
    }

    fn read_again(&self) {
        let changes_row = !matches!(
            self.request.action,
            Action::Start | Action::Stop | Action::Restart | Action::Run(_)
        );
        if changes_row {
            self.starts.read_library_again();
        }
    }

    async fn deliver(
        &self,
        detail: &ArrowDetail,
        variables: &Variables,
    ) -> Result<StartAnswer> {
        self.starts.still_on(&self.request.host)?;
        self.register(detail).await?;
        let answer = self.send(variables).await?;
        if answer == StartAnswer::Sent {
            self.use_up(detail);
        }
        self.read_again();
        Ok(answer)
    }

    pub(super) async fn run(&self) -> Result<StartAnswer> {
        let detail = fetch_arrow_detail(self.api.as_ref(), &self.request.namespace).await?;
        if Tried::Action(self.request.action.clone()).is_running_in(&detail) {
            return Ok(StartAnswer::UnderWay);
        }
        if let Some(answer) = self.check(&detail).await {
            return Ok(answer);
        }
        let mut variables = self.values(&detail).await?;
        let invalid = invalid_fields(&detail.variables, &variables);
        if !invalid.is_empty() && self.request.action != Action::Stop {
            return Ok(StartAnswer::FixValues(invalid));
        }
        match self.release_variables(&detail).await {
            Ok(release) => variables.extend(release),
            Err(failure) => return Ok(StartAnswer::ReleaseFailed(failure)),
        }
        let answer = self.deliver(&detail, &variables).await;
        let refusal = answer.as_ref().err();
        match refusal.and_then(|err| parent_to_open(err, &detail)) {
            Some(parent) => Ok(parent),
            None => answer,
        }
    }
}
