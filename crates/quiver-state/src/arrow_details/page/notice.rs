use super::{NoticeAction, NoticeSource, PageInput, PageNotice};
use crate::arrow_details::banner::{Action, EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use crate::arrow_details::platform::platform_name;
use crate::arrow_details::release_variables::release_error_message_key;
use crate::arrow_details::run_failure::reason_of;
use crate::arrow_details::tries::{ClosedRun, FailedTry, Tried, TryFailure};
use crate::arrow_details::variable_form::FieldError;
use crate::domain::{
    ActiveRun, ArrowDetail, ArrowState, DownloadJob, DownloadVerb, LastReturn, Outcome,
};
use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};

const NEXT_FIELD: &str = ", ";
const STEP_FAILED: &str = "step_failed";

fn because(
    line: String,
    reason: Option<String>,
    tr: &Translator,
) -> String {
    let Some(reason) = reason.filter(|reason| !reason.is_empty()) else {
        return line;
    };
    let params = Params::new().with("line", line).with("reason", reason);
    tr.t_with(page::BECAUSE, &params)
}

fn fields_line(fields: &[(String, FieldError)]) -> String {
    let lines: Vec<String> = fields
        .iter()
        .map(|(name, error)| format!("{name}: {}", error.message()))
        .collect();
    lines.join(NEXT_FIELD)
}

fn try_reason(
    failure: &TryFailure,
    tr: &Translator,
) -> String {
    match failure {
        TryFailure::Refused(message) => message.clone(),
        TryFailure::OtherPlatform(platform) => tr.t_with(
            page::OTHER_PLATFORM,
            &Params::new().with("platform", platform_name(platform)),
        ),
        TryFailure::FixValues(fields) => fields_line(fields),
        TryFailure::ReleaseFailed(failure) => tr.t(release_error_message_key(failure.kind.wire())),
    }
}

fn try_action(failed: &FailedTry) -> Option<NoticeAction> {
    match (&failed.failure, &failed.tried) {
        (TryFailure::OtherPlatform(_), Tried::Action(action)) => {
            Some(NoticeAction::Anyway(action.clone()))
        }
        (TryFailure::FixValues(_), _) => Some(NoticeAction::Configure),
        _ => None,
    }
}

fn of_try(
    failed: &FailedTry,
    name: &str,
    tr: &Translator,
) -> PageNotice {
    let reason = try_reason(&failed.failure, tr);
    PageNotice {
        line: because(failed.tried.failed_line(name, tr), Some(reason), tr),
        source: NoticeSource::Try,
        action: try_action(failed),
    }
}

fn tried_by(job: &DownloadJob) -> Tried {
    Tried::Action(match job.verb {
        DownloadVerb::Install => Action::Install,
        DownloadVerb::Update => Action::Update,
        DownloadVerb::Switch => Action::Switch { to: String::new() },
    })
}

fn of_job(
    job: &DownloadJob,
    detail: &ArrowDetail,
    tr: &Translator,
) -> PageNotice {
    let said = job
        .failure
        .as_ref()
        .map(|failure| failure.message.clone())
        .unwrap_or_default();
    let has_failed_step = job
        .failure
        .as_ref()
        .is_some_and(|failure| failure.code == STEP_FAILED);
    let last = detail.last_return.as_ref().filter(|_| has_failed_step);
    let step = last.and_then(reason_of);
    PageNotice {
        line: because(
            because(tried_by(job).failed_line(&detail.name, tr), Some(said), tr),
            step,
            tr,
        ),
        source: NoticeSource::Job(job.id.clone()),
        action: None,
    }
}

fn run_line(
    last: &LastReturn,
    name: &str,
    tr: &Translator,
) -> String {
    let tried = match last.method_name() {
        EXECUTE => {
            return tr.t_with(page::RUN_FAILED, &Params::new().with("name", name));
        }
        INSTALL => Tried::Action(Action::Install),
        UPDATE => Tried::Action(Action::Update),
        STOP => Tried::Action(Action::Stop),
        UNINSTALL => Tried::Uninstall,
        custom => Tried::Action(Action::Run(custom.into())),
    };
    tried.failed_line(name, tr)
}

fn is_about_now(
    detail: &ArrowDetail,
    last: &LastReturn,
) -> bool {
    let is_stop = last.method_name() == STOP;
    match detail.state {
        ArrowState::Running => is_stop,
        _ => detail.active_run.is_none(),
    }
}

fn failed_run<'a>(
    detail: &'a ArrowDetail,
    closed: Option<&ClosedRun>,
) -> Option<&'a LastReturn> {
    let main = detail
        .last_return
        .as_ref()
        .filter(|last| is_about_now(detail, last));
    let beside = detail
        .last_side_return
        .as_ref()
        .filter(|_| detail.side_run.is_none());
    [main, beside]
        .into_iter()
        .flatten()
        .filter(|last| last.outcome == Outcome::Failed)
        .find(|last| closed.is_none_or(|closed| !closed.is(last)))
}

fn is_the_run(run: &ActiveRun) -> bool {
    run.method_name() == EXECUTE
}

pub(super) fn notice(
    input: &PageInput<'_>,
    tr: &Translator,
) -> Option<PageNotice> {
    let detail = input.detail;
    if let Some(failed) = input.failed_try {
        return Some(of_try(failed, &detail.name, tr));
    }
    if let Some(job) = input.downloads.failed_job(&detail.namespace) {
        return Some(of_job(job, detail, tr));
    }
    if detail.state == ArrowState::Detached && detail.active_run.as_ref().is_none_or(is_the_run) {
        return Some(PageNotice {
            line: tr.t(page::LOST_TRACK),
            source: NoticeSource::LostTrack,
            action: None,
        });
    }
    let last = failed_run(detail, input.closed_run)?;
    Some(PageNotice {
        line: because(run_line(last, &detail.name, tr), reason_of(last), tr),
        source: NoticeSource::Run,
        action: None,
    })
}
