use super::because::because;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::run_failure::reason_of;
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{ArrowDetail, DownloadJob, DownloadVerb};
use crate::i18n::en::arrow_page::failed_tries;
use crate::i18n::{Key, Params, Translator};

const STEP_FAILED: &str = "step_failed";

fn failed_verb(verb: DownloadVerb) -> Key {
    match verb {
        DownloadVerb::Install => failed_tries::INSTALL,
        DownloadVerb::Update => failed_tries::UPDATE,
        DownloadVerb::Switch => failed_tries::SWITCH,
    }
}

pub(super) fn of_job(
    job: &DownloadJob,
    detail: &ArrowDetail,
    tr: &Translator,
) -> PageNotice {
    let failure = job.failure.as_ref();
    let has_failed_step = failure.is_some_and(|failure| failure.code == STEP_FAILED);
    let last = detail.last_return.as_ref().filter(|_| has_failed_step);
    let named = Params::new().with("name", detail.name.as_str());
    let line = tr.t_with(failed_verb(job.verb), &named);
    let said = failure.map(|failure| failure.message.clone());
    PageNotice {
        line: because(because(line, said, tr), last.and_then(reason_of), tr),
        source: NoticeSource::Job {
            id: job.id.clone(),
            run: last.map(ClosedRun::of),
        },
        action: None,
    }
}
