mod failed_need;
mod installing;
mod switching;

use std::sync::Arc;

use self::switching::may_go_on;
use super::checks::{adds_to_library, not_accepted, parent_to_open};
use super::run_values::RunValues;
use super::{StartAnswer, StartRequest, Starts};
use crate::arrow_details::banner::{variables_read, Action};
use crate::arrow_details::tries::{Tried, Turn};
use crate::arrow_details::variable_form::invalid_fields;
use crate::core_api::CoreApi;
use crate::domain::{ArrowDetail, ArrowState};
use crate::queries::arrow::fetch_arrow_detail;
use crate::queries::mutations::{Mutations, UpdateOutcome, Variables};
use crate::transport::http_status::GATEWAY_TIMEOUT;
use crate::{Error, Result};

pub(super) struct Attempt<'a> {
    pub(super) starts: &'a Starts,
    pub(super) request: &'a StartRequest,
    pub(super) api: Arc<dyn CoreApi>,
    pub(super) mutations: Mutations,
    pub(super) turn: &'a Turn,
}

fn run_that_reads(action: &Action) -> Option<Action> {
    match action {
        Action::Restart => Some(Action::Start),
        Action::Stop | Action::AddToLibrary | Action::Switch { .. } => None,
        run => Some(run.clone()),
    }
}

fn has_no_answer_yet(err: &Error) -> bool {
    matches!(err, Error::Api(answer) if answer.is_unanswered && answer.status == GATEWAY_TIMEOUT)
}

impl<'a> Attempt<'a> {
    pub(super) fn new(
        starts: &'a Starts,
        request: &'a StartRequest,
        turn: &'a Turn,
        api: Arc<dyn CoreApi>,
    ) -> Self {
        Self {
            starts,
            request,
            turn,
            mutations: Mutations::new(api.clone(), starts.queries.clone()),
            api,
        }
    }

    fn is_new_to_the_library(
        &self,
        detail: &ArrowDetail,
    ) -> bool {
        !detail.user_installed && adds_to_library(&self.request.action)
    }

    async fn take_out_again(&self) {
        let (host, namespace) = (&self.request.host, &self.request.namespace);
        let api = Arc::clone(&self.api);
        if let Err(err) = self.starts.take_back(api, host, namespace).await {
            let reason = err.without_what_core_said();
            log::warn!("{namespace} stays in the library though its start was refused: {reason}");
        }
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
        detail: &ArrowDetail,
        values: &mut RunValues,
    ) -> Result<StartAnswer> {
        let action = &self.request.action;
        let lasts = matches!(action, Action::Update | Action::Switch { .. }) || action.installs();
        match self.ask_core(detail, values).await {
            Err(err) if lasts && has_no_answer_yet(&err) => Ok(StartAnswer::Sent),
            answer => answer,
        }
    }

    async fn ask_core(
        &self,
        detail: &ArrowDetail,
        values: &mut RunValues,
    ) -> Result<StartAnswer> {
        let (namespace, mutations) = (&self.request.namespace, &self.mutations);
        let variables = &values.variables;
        let sent = match &self.request.action {
            Action::Update => return self.update(variables).await,
            Action::AddToLibrary => Ok(()),
            Action::Switch { to } => self.switch(to, variables).await,
            Action::Restart => return self.restart(detail, values).await,
            Action::Install | Action::Reinstall => self.install(variables).await,
            Action::Start => mutations.execute_arrow(namespace, variables).await,
            Action::Stop => mutations.stop(namespace, variables).await,
            Action::Run(method) => mutations.execute(namespace, method, variables).await,
        };
        sent.map(|()| StartAnswer::Sent)
    }

    fn use_up(
        &self,
        detail: &ArrowDetail,
        sent: &Variables,
    ) {
        let host = &self.starts.host;
        let platform = host.platform_of(&self.request.host).unwrap_or_default();
        let read = run_that_reads(&self.request.action)
            .map(|run| variables_read(detail, &platform, &run))
            .unwrap_or_default();
        let request = self.request;
        self.starts
            .saved
            .run_accepted(&request.host, &request.namespace, &read, sent);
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

    async fn register_and_send(
        &self,
        detail: &ArrowDetail,
        values: &mut RunValues,
    ) -> Result<StartAnswer> {
        if !self.is_new_to_the_library(detail) {
            return self.send(detail, values).await;
        }
        self.mutations
            .register_arrow(&self.request.namespace)
            .await?;
        let answer = self.send(detail, values).await;
        let is_refused = answer.as_ref().is_err_and(|err| !may_go_on(err));
        if is_refused && !self.turn.later.is_replaced() {
            self.take_out_again().await;
        }
        answer
    }

    async fn deliver(
        &self,
        detail: &ArrowDetail,
        values: &mut RunValues,
    ) -> Result<StartAnswer> {
        self.starts.still_on(&self.request.host)?;
        if self.request.action != Action::Restart {
            self.turn.later.mark_sent();
        }
        let answer = self.register_and_send(detail, values).await;
        if answer == Ok(StartAnswer::Sent) {
            self.use_up(detail, &values.variables);
        }
        self.read_again();
        answer
    }

    fn has_stopped_already(&self) -> bool {
        let state = self.starts.arrows.live_state(&self.request.namespace);
        let has_stopped = state.is_some_and(ArrowState::has_stopped);
        has_stopped && self.request.action == Action::Stop
    }

    pub(super) async fn run(&self) -> Result<StartAnswer> {
        if self.has_stopped_already() {
            return Ok(StartAnswer::UpToDate);
        }
        let detail = fetch_arrow_detail(self.api.as_ref(), &self.request.namespace).await?;
        if Tried::Action(self.request.action.clone()).is_running_in(&detail) {
            return Ok(StartAnswer::UnderWay);
        }
        if let Some(answer) = self.check(&detail).await {
            return Ok(answer);
        }
        let mut values = self.values(&detail).await?;
        let invalid = invalid_fields(&detail.variables, &values.variables);
        if !invalid.is_empty() && self.request.action != Action::Stop {
            return Ok(StartAnswer::FixValues(invalid));
        }
        match self.release_variables(&detail).await {
            Ok(release) => values.variables.extend(release),
            Err(failure) => return Ok(StartAnswer::ReleaseFailed(failure)),
        }
        let answer = self.deliver(&detail, &mut values).await;
        let refusal = answer.as_ref().err();
        let known = refusal
            .and_then(|err| parent_to_open(err, &detail).or_else(|| not_accepted(err, &detail)));
        match known {
            Some(known) => Ok(known),
            None => answer,
        }
    }
}
