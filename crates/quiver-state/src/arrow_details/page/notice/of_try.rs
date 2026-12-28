use super::about::About;
use super::because::because;
use super::said::Said;
use super::{NoticeAction, NoticeSource, PageNotice};
use crate::arrow_details::banner::Action;
use crate::arrow_details::platform::platform_name;
use crate::arrow_details::release_variables::release_error_text;
use crate::arrow_details::tries::{FailedTry, Tried, TryFailure};
use crate::arrow_details::variable_form::FieldError;
use crate::i18n::en::arrow_page::{failed_tries, page};
use crate::i18n::{Params, Translator};

const NEXT: &str = ", ";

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
    because(line, Some(message.into()), tr)
}

fn reason(
    failure: &TryFailure,
    about: &About<'_>,
    tr: &Translator,
) -> String {
    match failure {
        TryFailure::Refused(message) => message.clone(),
        TryFailure::NotAccepted { refusal, message } => {
            let name_of = |namespace: &str| about.name_of(namespace);
            let reason = refusal.reason(about.namespace, about.parent, name_of);
            reason.map_or_else(|| message.clone(), |reason| reason.text(tr))
        }
        TryFailure::ExtensionStays {
            extensions,
            message,
        } => stays_line(extensions, message, tr),
        TryFailure::OtherPlatform(platform) => tr.t_with(
            page::OTHER_PLATFORM,
            &Params::new().with("platform", platform_name(platform)),
        ),
        TryFailure::FixValues(fields) => fields_line(fields),
        TryFailure::ReleaseFailed(failure) => {
            release_error_text(failure.kind, about.other_host, tr)
        }
    }
}

fn action(failed: &FailedTry) -> Option<NoticeAction> {
    match (&failed.failure, &failed.tried) {
        (TryFailure::OtherPlatform(_), Tried::Action(action @ Action::AddToLibrary)) => {
            Some(NoticeAction::Anyway {
                action: action.clone(),
                arrow: failed.acts_on.clone(),
            })
        }
        (TryFailure::FixValues(_), _) => Some(NoticeAction::Configure),
        _ => None,
    }
}

pub(super) fn of_try(
    failed: &FailedTry,
    about: &About<'_>,
    tr: &Translator,
) -> PageNotice {
    let reason = reason(&failed.failure, about, tr);
    let said = Said::of_a_try(&failed.tried, about.name, tr).because(Some(&reason), tr);
    PageNotice {
        line: said.line,
        short: said.short,
        source: NoticeSource::Try,
        action: action(failed),
    }
}
