use super::{PlatformCheck, StartAnswer, StartRequest, Starts};
use crate::arrow_details::banner::Action;
use crate::consent::{asked_by, uncovered, ConsentArrow, ConsentQuestion};
use crate::domain::{is_platform_supported, ArrowDetail, ConsentPermission};
use crate::extensions::missing_parent;
use crate::queries::arrow::fetch_arrow_detail;
use crate::Error;

const PARENT_MISSING: &str = "extension_parent_missing";

pub(super) fn adds_to_library(action: &Action) -> bool {
    matches!(
        action,
        Action::Install | Action::Reinstall | Action::Start | Action::AddToLibrary
    )
}

fn installs(action: &Action) -> bool {
    matches!(action, Action::Install | Action::Reinstall)
}

fn is_parent_missing(err: &Error) -> bool {
    matches!(err, Error::Api(refused) if refused.code.as_deref() == Some(PARENT_MISSING))
}

pub(super) fn parent_to_open(
    err: &Error,
    detail: &ArrowDetail,
) -> Option<StartAnswer> {
    let extends = detail.extends.as_ref()?;
    is_parent_missing(err).then(|| StartAnswer::OpenParent(extends.namespace.clone()))
}

impl Starts {
    fn check_platform(
        &self,
        request: &StartRequest,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        let is_new = adds_to_library(&request.action) && !detail.user_installed;
        if !is_new || request.platform_check == PlatformCheck::Accepted {
            return None;
        }
        let platform = self.host.platform()?;
        let is_supported = is_platform_supported(&detail.targets, &platform);
        (!is_supported).then_some(StartAnswer::OtherPlatform(platform))
    }

    fn check_parent(
        &self,
        request: &StartRequest,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        if !installs(&request.action) {
            return None;
        }
        missing_parent(&self.arrows.entries(), detail).map(StartAnswer::OpenParent)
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
                Err(err) => log::warn!("consent: {} could not be read: {err}", permission.arrow),
            }
        }
        arrows
    }

    async fn check_consent(
        &self,
        request: &StartRequest,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        let method = request.action.method()?;
        let asked = asked_by(detail, method);
        let host = self.host.id();
        let mut allowed = self.saved.allowed(&host, &request.namespace, method);
        allowed.extend(request.allowed.clone());
        let new = uncovered(&asked, &allowed);
        if !new.is_empty() {
            let arrows = self.named_in(detail, &new).await;
            let question = ConsentQuestion::new(detail, &request.action, &new, asked, &arrows);
            return Some(StartAnswer::AskConsent(question));
        }
        if !request.allowed.is_empty() {
            self.remember(request, method);
        }
        None
    }

    fn remember(
        &self,
        request: &StartRequest,
        method: &str,
    ) {
        let saved = self.saved.allow(
            &self.host.id(),
            &request.namespace,
            method,
            &request.allowed,
        );
        if let Err(err) = saved {
            log::error!("consent: the answer could not be saved: {err}");
        }
    }

    pub(super) async fn check(
        &self,
        request: &StartRequest,
        detail: &ArrowDetail,
    ) -> Option<StartAnswer> {
        if let Some(answer) = self.check_parent(request, detail) {
            return Some(answer);
        }
        if let Some(answer) = self.check_platform(request, detail) {
            return Some(answer);
        }
        self.check_consent(request, detail).await
    }
}
