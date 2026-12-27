use super::attempt::Attempt;
use super::{PlatformCheck, StartAnswer};
use crate::arrow_details::banner::Action;
use crate::consent::{asked_by, uncovered, ConsentArrow, ConsentQuestion};
use crate::domain::{is_platform_supported, ArrowDetail, ConsentPermission};
use crate::extensions::missing_parent;
use crate::queries::arrow::fetch_arrow_detail;
use crate::Error;

const PARENT_MISSING: &str = "extension_parent_missing";
const NO_APP: &str = "no_app";

pub(super) fn adds_to_library(action: &Action) -> bool {
    matches!(
        action,
        Action::Install | Action::Reinstall | Action::Start | Action::AddToLibrary
    )
}

fn installs(action: &Action) -> bool {
    matches!(action, Action::Install | Action::Reinstall)
}

fn is_refused_with(
    err: &Error,
    code: &str,
) -> bool {
    matches!(err, Error::Api(refused) if refused.code.as_deref() == Some(code))
}

pub(super) fn has_no_app(err: &Error) -> bool {
    is_refused_with(err, NO_APP)
}

pub(super) fn parent_to_open(
    err: &Error,
    detail: &ArrowDetail,
) -> Option<StartAnswer> {
    let extends = detail.extends.as_ref()?;
    is_refused_with(err, PARENT_MISSING).then(|| StartAnswer::OpenParent(extends.namespace.clone()))
}

impl Attempt<'_> {
    fn check_parent(
        &self,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        if !installs(&self.request.action) {
            return None;
        }
        missing_parent(&self.starts.arrows.entries(), detail).map(StartAnswer::OpenParent)
    }

    fn check_platform(
        &self,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        let is_new = adds_to_library(&self.request.action) && !detail.user_installed;
        if !is_new || self.request.platform_check == PlatformCheck::Accepted {
            return None;
        }
        let platform = self.starts.host.platform_of(&self.request.host)?;
        let is_supported = is_platform_supported(&detail.targets, &platform);
        (!is_supported).then_some(StartAnswer::OtherPlatform(platform))
    }

    async fn named_in(
        &self,
        detail: &ArrowDetail,
        permissions: &[ConsentPermission],
    ) -> Vec<ConsentArrow> {
        let mut arrows = vec![ConsentArrow::of(detail)];
        for permission in permissions {
            if arrows.iter().any(|a| a.namespace == permission.arrow) {
                continue;
            }
            match fetch_arrow_detail(self.api.as_ref(), &permission.arrow).await {
                Ok(service) => arrows.push(ConsentArrow::of(&service)),
                Err(err) => log::warn!(
                    "consent: {} could not be read: {}",
                    permission.arrow,
                    err.without_what_core_said()
                ),
            }
        }
        arrows
    }

    async fn check_consent(
        &self,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        let request = self.request;
        let method = request.action.method()?;
        let asked = asked_by(detail, method);
        let saved = &self.starts.saved;
        let mut allowed = saved.allowed(&request.host, &request.namespace, method);
        allowed.extend(request.allowed.clone());
        let new = uncovered(&asked, &allowed);
        if !new.is_empty() {
            let arrows = self.named_in(detail, &new).await;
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
