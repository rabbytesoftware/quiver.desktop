use super::because::because;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::run_failure::{reason_of, run_that_broke};
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{DownloadJob, DownloadVerb, LastReturn};
use crate::i18n::en::arrow_page::failed_tries;
use crate::i18n::{Key, Params, Translator};

fn failed_verb(verb: DownloadVerb) -> Key {
    match verb {
        DownloadVerb::Install => failed_tries::INSTALL,
        DownloadVerb::Update => failed_tries::UPDATE,
        DownloadVerb::Switch => failed_tries::SWITCH,
    }
}

pub(super) fn of_job(
    job: &DownloadJob,
    name: &str,
    last_return: Option<&LastReturn>,
    tr: &Translator,
) -> PageNotice {
    let last = run_that_broke(job, last_return);
    let named = Params::new().with("name", name);
    let line = tr.t_with(failed_verb(job.verb), &named);
    let said = || job.failure.as_ref().map(|failure| failure.message.clone());
    let reason = last.and_then(reason_of).or_else(said);
    PageNotice {
        line: because(line, reason, tr),
        source: NoticeSource::Job {
            id: job.id.clone(),
            run: last.map(ClosedRun::of),
        },
        action: None,
    }
}
