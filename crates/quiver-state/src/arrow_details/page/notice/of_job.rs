use super::said::Said;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::banner::Action;
use crate::arrow_details::run_failure::{reason_of, run_that_broke};
use crate::arrow_details::tries::{ClosedRun, Tried};
use crate::domain::{DownloadJob, DownloadVerb, LastReturn};
use crate::i18n::Translator;
use crate::namespace::selector_of;

fn tried(job: &DownloadJob) -> Tried {
    let to = job.switch_to.as_deref().map(selector_of);
    Tried::Action(match job.verb {
        DownloadVerb::Install => Action::Install,
        DownloadVerb::Update => Action::Update,
        DownloadVerb::Switch => Action::Switch {
            to: to.unwrap_or_default().into(),
        },
    })
}

pub(super) fn of_job(
    job: &DownloadJob,
    name: &str,
    last_return: Option<&LastReturn>,
    tr: &Translator,
) -> PageNotice {
    let last = run_that_broke(job, last_return);
    let message = || job.failure.as_ref().map(|failure| failure.message.clone());
    let reason = last.and_then(reason_of).or_else(message);
    let said = Said::of_a_try(&tried(job), name, tr).because(reason.as_deref(), tr);
    PageNotice {
        line: said.line,
        short: said.short,
        source: NoticeSource::Job {
            id: job.id.clone(),
            run: last.map(ClosedRun::of),
        },
        action: None,
    }
}
