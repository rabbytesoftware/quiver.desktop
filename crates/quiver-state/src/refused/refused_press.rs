use super::sentence::with_its_end;
use super::{reason_of, sentence, TriedArrow, WayOn};
use crate::arrow_details::banner::Action;
use crate::arrow_details::invoke::StartRequest;
use crate::arrow_details::not_accepted::Refusal;
use crate::arrow_details::platform::platform_name;
use crate::arrow_details::release_variables::release_error_text;
use crate::arrow_details::tries::{Tried, TryFailure};
use crate::arrow_details::variable_form::FieldError;
use crate::i18n::en::arrow_page::{failed_tries, page};
use crate::i18n::en::sidebar;
use crate::i18n::{Params, Translator};
use crate::namespace::name_in;
use crate::Error;

const MISSING_VALUE: &str = "missing_variable";
const NEXT: &str = ", ";
const BETWEEN_SENTENCES: &str = " ";

#[derive(Debug, Clone, PartialEq)]
pub struct RefusedPress {
    pub title: String,
    pub reason: Option<String>,
    pub way_on: Option<WayOn>,
}

fn fields_line(fields: &[(String, FieldError)]) -> String {
    let lines: Vec<String> = fields
        .iter()
        .map(|(name, error)| format!("{name}: {}", error.message()))
        .collect();
    lines.join(NEXT)
}

fn stays_line(
    extensions: &[String],
    message: &str,
    tr: &Translator,
) -> String {
    let named = Params::new().with("extensions", extensions.join(NEXT));
    let line = tr.t_with(failed_tries::EXTENSION_STAYS, &named);
    if message.is_empty() {
        return line;
    }
    let because = Params::new().with("line", line).with("reason", message);
    tr.t_with(page::BECAUSE, &because)
}

fn parent_line(
    parent: &str,
    arrow: &TriedArrow<'_>,
    tr: &Translator,
) -> String {
    let named = arrow.name_of(parent);
    let named = named.unwrap_or_else(|| name_in(parent).to_owned());
    tr.t_with(
        failed_tries::PARENT_MISSING,
        &Params::new().with("parent", named),
    )
}

fn not_accepted_line(
    refusal: &Refusal,
    parent: Option<&str>,
    message: &str,
    arrow: &TriedArrow<'_>,
    tr: &Translator,
) -> String {
    let name_of = |namespace: &str| arrow.name_of(namespace);
    match refusal.reason(arrow.namespace, parent, name_of) {
        Some(reason) => reason.text(tr),
        None => sentence(message),
    }
}

fn reason(
    failure: &TryFailure,
    arrow: &TriedArrow<'_>,
    tr: &Translator,
) -> String {
    let said = match failure {
        TryFailure::Failed(error) => reason_of(error, tr),
        TryFailure::Refused(message) => sentence(message),
        TryFailure::NotAccepted {
            refusal,
            parent,
            message,
        } => not_accepted_line(refusal, parent.as_deref(), message, arrow, tr),
        TryFailure::ExtensionStays {
            extensions,
            message,
        } => stays_line(extensions, message, tr),
        TryFailure::OtherPlatform(platform) => {
            let named = Params::new().with("platform", platform_name(platform));
            tr.t_with(page::UNFIT, &named)
        }
        TryFailure::ParentMissing(parent) => parent_line(parent, arrow, tr),
        TryFailure::FixValues(fields) => fields_line(fields),
        TryFailure::ReleaseFailed(failure) => {
            release_error_text(failure.kind, arrow.other_host, tr)
        }
    };
    with_its_end(&said)
}

fn can_be_configured(failure: &TryFailure) -> bool {
    match failure {
        TryFailure::FixValues(_) => true,
        TryFailure::Failed(Error::Api(answer)) => answer.code.as_deref() == Some(MISSING_VALUE),
        _ => false,
    }
}

fn way_on(
    request: &StartRequest,
    failure: &TryFailure,
) -> Option<WayOn> {
    match (failure, &request.action) {
        (TryFailure::OtherPlatform(_), Action::AddToLibrary) => {
            Some(WayOn::Anyway(request.clone().on_any_platform()))
        }
        (failure, _) if can_be_configured(failure) => Some(WayOn::Configure {
            host: request.host.clone(),
            arrow: request.shown_on.clone(),
        }),
        _ => None,
    }
}

impl RefusedPress {
    pub fn saying(
        title: String,
        reason: String,
    ) -> Self {
        Self {
            title,
            reason: Some(reason).filter(|reason| !reason.is_empty()),
            way_on: None,
        }
    }

    pub fn of(
        title: String,
        error: &Error,
        tr: &Translator,
    ) -> Self {
        Self::saying(title, reason_of(error, tr))
    }

    pub fn of_try(
        tried: &Tried,
        failure: &TryFailure,
        arrow: &TriedArrow<'_>,
        tr: &Translator,
    ) -> Self {
        let title = tried.failed_line(arrow.name, tr);
        Self::saying(title, reason(failure, arrow, tr))
    }

    pub fn of_start(
        request: &StartRequest,
        failure: &TryFailure,
        arrow: &TriedArrow<'_>,
        tr: &Translator,
    ) -> Self {
        let tried = Tried::Action(request.action.clone());
        Self {
            way_on: way_on(request, failure),
            ..Self::of_try(&tried, failure, arrow, tr)
        }
    }

    pub fn on_another_host(
        title: String,
        tr: &Translator,
    ) -> Self {
        Self::of(title, &Error::HostChanged, tr)
    }

    pub fn without_core(
        title: String,
        tr: &Translator,
    ) -> Self {
        Self::saying(title, tr.t(sidebar::UNREACHABLE))
    }

    pub fn in_one_line(&self) -> String {
        let Some(reason) = &self.reason else {
            return self.title.clone();
        };
        [with_its_end(&self.title), reason.clone()].join(BETWEEN_SENTENCES)
    }
}

#[cfg(test)]
mod tests;
