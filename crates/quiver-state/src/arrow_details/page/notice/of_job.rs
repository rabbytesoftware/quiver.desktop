use super::said::Said;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::banner::Action;
use crate::arrow_details::job_failure::JobReason;
use crate::arrow_details::run_failure::run_that_broke;
use crate::arrow_details::tries::{ClosedRun, Tried};
use crate::domain::{ArrowEntry, DownloadJob, DownloadVerb};
use crate::downloads::HostDownloads;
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
    downloads: &HostDownloads,
    entries: &[ArrowEntry],
    tr: &Translator,
) -> PageNotice {
    let last = run_that_broke(job, downloads.last_return_of(job));
    let name_of = |namespace: &str| {
        let row = entries.iter().find(|entry| entry.namespace == namespace);
        row.map(|entry| entry.name.clone())
    };
    let reason = JobReason::of(job, downloads, name_of).text(tr);
    let said = Said::of_a_try(&tried(job), name, tr).because(Some(&reason), tr);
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
