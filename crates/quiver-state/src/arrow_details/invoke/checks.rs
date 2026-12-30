use futures_util::future::join_all;

use super::attempt::Attempt;
use super::{PlatformCheck, StartAnswer};
use crate::arrow_details::banner::{Action, EXECUTE};
use crate::arrow_details::not_accepted::Refusal;
use crate::arrow_details::unfit::{has_no_target, is_unfit_as_read};
use crate::consent::{asked_by, uncovered, ConsentArrow, ConsentQuestion};
use crate::domain::{ArrowDetail, ConsentPermission, DependencyType};
use crate::extensions::{missing_parent, parent_of};
use crate::queries::arrow::{fetch_arrow_detail, fetch_dependencies};
use crate::Error;

const PARENT_MISSING: &str = "extension_parent_missing";

pub(super) fn adds_to_library(action: &Action) -> bool {
    matches!(
        action,
        Action::Install | Action::Reinstall | Action::Start | Action::AddToLibrary
    )
}

fn is_refused_with(
    err: &Error,
    code: &str,
) -> bool {
    matches!(err, Error::Api(refused) if refused.code.as_deref() == Some(code))
}

pub(super) fn parent_to_open(
    err: &Error,
    detail: &ArrowDetail,
) -> Option<StartAnswer> {
    let extends = detail.extends.as_ref()?;
    is_refused_with(err, PARENT_MISSING).then(|| StartAnswer::OpenParent(extends.namespace.clone()))
}

pub(super) fn not_accepted(
    err: &Error,
    detail: &ArrowDetail,
) -> Option<StartAnswer> {
    let Error::Api(answer) = err else {
        return None;
    };
    let parent = parent_of(detail.parent.as_deref(), detail.extends.as_ref());
    Some(StartAnswer::NotAccepted {
        refusal: Refusal::in_answer(answer)?.with_steps_of(&detail.targets),
        parent: parent.map(Into::into),
        message: answer.message.clone(),
    })
}

impl Attempt<'_> {
    fn check_parent(
        &self,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        if !self.request.action.installs() {
            return None;
        }
        missing_parent(&self.starts.arrows.entries(), detail).map(StartAnswer::OpenParent)
    }

    fn check_platform(
        &self,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        let action = &self.request.action;
        let is_new = adds_to_library(action) && !detail.user_installed;
        let is_asked = is_new || action.installs();
        if !is_asked || self.request.platform_check == PlatformCheck::Accepted {
            return None;
        }
        let platform = self.starts.host.platform_of(&self.request.host)?;
        let is_unfit = match action.installs() {
            true => is_unfit_as_read(detail, &platform),
            false => has_no_target(detail, &platform),
        };
        is_unfit.then_some(StartAnswer::OtherPlatform(platform))
    }

    async fn services_started_with(
        &self,
        detail: &ArrowDetail,
        method: &str,
    ) -> Vec<ArrowDetail> {
        if method != EXECUTE || !detail.state.is_installed() {
            return Vec::new();
        }
        let needed = fetch_dependencies(self.api.as_ref(), &detail.namespace).await;
        let needed = needed.unwrap_or_else(|err| {
            let reason = err.without_what_core_said();
            log::warn!(
                "consent: the services of {} are unknown: {reason}",
                detail.namespace
            );
            Vec::new()
        });
        let services = needed
            .into_iter()
            .filter(|needed| needed.dep_type == DependencyType::Service);
        let read = join_all(services.map(|service| self.service(service.namespace))).await;
        read.into_iter().flatten().collect()
    }

    async fn service(
        &self,
        namespace: String,
    ) -> Option<ArrowDetail> {
        fetch_arrow_detail(self.api.as_ref(), &namespace)
            .await
            .inspect_err(|err| {
                let reason = err.without_what_core_said();
                log::warn!("consent: {namespace} could not be read: {reason}");
            })
            .ok()
    }

    async fn check_consent(
        &self,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        let request = self.request;
        let method = request.action.method()?;
        let platform = self.starts.host.platform_of(&request.host);
        let platform = platform.unwrap_or_default();
        let services = self.services_started_with(detail, method).await;
        let started = || std::iter::once(detail).chain(&services);
        let asked: Vec<ConsentPermission> = started()
            .filter_map(|arrow| asked_by(arrow, &platform, method))
            .collect();
        let saved = &self.starts.saved;
        let mut allowed = saved.allowed(&request.host, &request.namespace, method);
        allowed.extend(request.allowed.clone());
        let new = uncovered(&asked, &allowed);
        if !new.is_empty() {
            let arrows: Vec<ConsentArrow> = started().map(ConsentArrow::of).collect();
            let question = ConsentQuestion::new(detail, &request.action, &new, asked, &arrows);
            return Some(StartAnswer::AskConsent(question));
        }
        if !request.allowed.is_empty() {
            self.remember(method);
        }
        None
    }

    fn remember(
        &self,
        method: &str,
    ) {
        let request = self.request;
        let saved =
            self.starts
                .saved
                .allow(&request.host, &request.namespace, method, &request.allowed);
        if let Err(err) = saved {
            log::error!("consent: the answer could not be saved: {err}");
        }
    }

    pub(super) async fn check(
        &self,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        if let Some(answer) = self.check_parent(detail) {
            return Some(answer);
        }
        if let Some(answer) = self.check_platform(detail) {
            return Some(answer);
        }
        self.check_consent(detail).await
    }
}
