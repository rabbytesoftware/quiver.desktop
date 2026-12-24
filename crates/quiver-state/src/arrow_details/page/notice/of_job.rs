use super::because::because;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::run_failure::reason_of;
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{DownloadJob, DownloadVerb, LastReturn};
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

fn step_that_failed<'a>(
    job: &DownloadJob,
    last_return: Option<&'a LastReturn>,
) -> Option<&'a LastReturn> {
    let failure = job.failure.as_ref();
    let has_failed_step = failure.is_some_and(|failure| failure.code == STEP_FAILED);
    last_return.filter(|_| has_failed_step)
}

pub fn reason_of_job(
    job: &DownloadJob,
    last_return: Option<&LastReturn>,
    tr: &Translator,
) -> Option<String> {
    let said = job.failure.as_ref().map(|failure| failure.message.clone());
    let of_step = step_that_failed(job, last_return).and_then(reason_of);
    match said.filter(|said| !said.is_empty()) {
        Some(said) => Some(because(said, of_step, tr)),
        None => of_step,
    }
}

pub(super) fn of_job(
    job: &DownloadJob,
    name: &str,
    last_return: Option<&LastReturn>,
    tr: &Translator,
) -> PageNotice {
    let named = Params::new().with("name", name);
    let line = tr.t_with(failed_verb(job.verb), &named);
    PageNotice {
        line: because(line, reason_of_job(job, last_return, tr), tr),
        source: NoticeSource::Job {
            id: job.id.clone(),
            run: step_that_failed(job, last_return).map(ClosedRun::of),
        },
        action: None,
    }
}
