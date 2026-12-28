use super::about::About;
use super::failed_work::FailedWork;
use super::said::Said;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::job_failure::JobReason;
use crate::arrow_details::run_failure::run_that_broke;
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{DownloadJob, DownloadVerb};
use crate::downloads::HostDownloads;
use crate::i18n::Translator;

fn failed(job: &DownloadJob) -> FailedWork<'_> {
    match job.verb {
        DownloadVerb::Install => FailedWork::Install,
        DownloadVerb::Update => FailedWork::Update,
        DownloadVerb::Switch => FailedWork::Switch,
    }
}

pub(super) fn of_job(
    job: &DownloadJob,
    about: &About<'_>,
    downloads: &HostDownloads,
    tr: &Translator,
) -> PageNotice {
    let last = run_that_broke(job, downloads.last_return_of(job));
    let name_of = |namespace: &str| about.name_of(namespace);
    let reason = JobReason::of(job, downloads, about.parent, name_of).text(tr);
    let said = Said::of(failed(job), about.name, tr).because(Some(&reason), tr);
    PageNotice {
        line: said.line,
        short: said.short,
        source: NoticeSource::Job {
            id: job.id.clone(),
            run: last.map(ClosedRun::of),
        },
    }
}
