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
use crate::i18n::{Key, Params, Translator};
use crate::namespace::name_in;
use crate::Error;

const MISSING_VALUE: &str = "missing_variable";
const WRONG_STATE: &str = "state_violation";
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

fn about_another_line(
    line: Key,
    namespace: &str,
    reason: &str,
    arrow: &TriedArrow<'_>,
    tr: &Translator,
) -> String {
    let name = arrow.name_of(namespace);
    let name = name.unwrap_or_else(|| name_in(namespace).to_owned());
    let line = tr.t_with(line, &Params::new().with("name", name));
    if reason.is_empty() {
        return line;
    }
    let because = Params::new().with("line", line).with("reason", reason);
    tr.t_with(page::BECAUSE, &because)
}

fn is_still_finishing(
    tried: &Tried,
    failure: &TryFailure,
    arrow: &TriedArrow<'_>,
) -> bool {
    let changes_version = matches!(tried, Tried::Action(Action::Update | Action::Switch { .. }));
    let TryFailure::Failed(Error::Api(answer)) = failure else {
        return false;
    };
    let is_wrong_state = answer.code.as_deref() == Some(WRONG_STATE);
    let is_about_it = is_wrong_state && answer.affected_arrow().is_none();
    changes_version && is_about_it && arrow.is_at_rest()
}

fn service_of<'a>(
    tried: &Tried,
    failure: &'a TryFailure,
    arrow: &TriedArrow<'_>,
) -> Option<&'a str> {
    let starts = matches!(tried, Tried::Action(Action::Start | Action::Restart));
    let TryFailure::Failed(Error::Api(answer)) = failure else {
        return None;
    };
    let affected = answer.affected_arrow().filter(|_| starts);
    affected.filter(|namespace| *namespace != arrow.namespace)
}

fn not_accepted_line(
    refusal: &Refusal,
    parent: Option<&str>,
    message: &str,
    arrow: &TriedArrow<'_>,
    tr: &Translator,
) -> String {
    let name_of = |namespace: &str| arrow.name_of(namespace);
    match refusal.reason(parent, name_of) {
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
        TryFailure::Failed(Error::NeedNotInstalled { namespace, reason }) => {
            let reason = reason.as_deref().unwrap_or_default();
            about_another_line(failed_tries::DEPENDENCY, namespace, reason, arrow, tr)
        }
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

fn arrow_to_configure(
    request: &StartRequest,
    failure: &TryFailure,
) -> Option<String> {
    let shown = || Some(request.shown_on.clone());
    let answer = match failure {
        TryFailure::FixValues(_) => return shown(),
        TryFailure::Failed(Error::Api(answer)) => answer,
        _ => return None,
    };
    if answer.code.as_deref() != Some(MISSING_VALUE) {
        return None;
    }
    if let Some(service) = answer.affected_arrow() {
        return Some(service.to_owned());
    }
    let is_switch = matches!(request.action, Action::Switch { .. });
    let new_row = answer.namespace.clone().filter(|_| is_switch);
    new_row.or_else(shown)
}

fn way_on(
    request: &StartRequest,
    failure: &TryFailure,
) -> Option<WayOn> {
    let is_added = request.action == Action::AddToLibrary;
    if matches!(failure, TryFailure::OtherPlatform(_)) && is_added {
        return Some(WayOn::Anyway(request.clone().on_any_platform()));
    }
    Some(WayOn::Configure {
        host: request.host.clone(),
        arrow: arrow_to_configure(request, failure)?,
    })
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
        if is_still_finishing(tried, failure, arrow) {
            return Self::saying(
                title,
                with_its_end(&tr.t(failed_tries::LAST_UPDATE_GOES_ON)),
            );
        }
        let said = reason(failure, arrow, tr);
        let said = match service_of(tried, failure, arrow) {
            Some(service) => about_another_line(failed_tries::START, service, &said, arrow, tr),
            None => said,
        };
        Self::saying(title, said)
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
