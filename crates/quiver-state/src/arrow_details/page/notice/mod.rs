mod about;
mod because;
mod notice_action;
mod notice_source;
mod of_job;
mod of_run;
mod of_try;
mod page_notice;
mod said;

pub use notice_action::NoticeAction;
pub use notice_source::NoticeSource;
pub use page_notice::PageNotice;

use self::about::About;
use self::of_job::of_job;
use self::of_run::{of_main_run, of_run};
use self::of_try::of_try;
use super::PageInput;
use crate::arrow_details::banner::EXECUTE;
use crate::arrow_details::platform::platform_name;
use crate::arrow_details::tries::FailedTry;
use crate::domain::{ActiveRun, ArrowDetail, ArrowEntry, ArrowState, DownloadJob};
use crate::downloads::HostDownloads;
use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};

fn is_the_run(run: &ActiveRun) -> bool {
    run.method_name() == EXECUTE
}

fn has_lost_track(detail: &ArrowDetail) -> bool {
    detail.state == ArrowState::Detached && detail.active_run.as_ref().is_none_or(is_the_run)
}

pub(crate) fn not_made_for(
    platform: &str,
    tr: &Translator,
) -> PageNotice {
    let named = Params::new().with("platform", platform_name(platform));
    standing(tr.t_with(page::UNFIT, &named), NoticeSource::Unfit)
}

fn standing(
    line: String,
    source: NoticeSource,
) -> PageNotice {
    PageNotice {
        short: line.clone(),
        line,
        source,
        action: None,
    }
}

pub fn failed_job<'a>(
    downloads: &'a HostDownloads,
    namespace: &str,
) -> Option<&'a DownloadJob> {
    let has_job = downloads.active_job(namespace).is_some();
    downloads.failed_job(namespace).filter(|_| !has_job)
}

pub(in crate::arrow_details) fn notice_of_a_row(
    entry: &ArrowEntry,
    failed: Option<&FailedTry>,
    downloads: &HostDownloads,
    entries: &[ArrowEntry],
    tr: &Translator,
) -> Option<PageNotice> {
    if let Some(failed) = failed {
        return Some(of_try(failed, &About::row(entry, entries), tr));
    }
    let job = failed_job(downloads, &entry.namespace)?;
    Some(of_job(job, &About::row(entry, entries), downloads, tr))
}

pub(super) fn notice(
    input: &PageInput<'_>,
    tr: &Translator,
) -> Option<PageNotice> {
    let (detail, downloads) = (input.detail, input.downloads);
    let about = About::page(detail, input.entries, input.other_host);
    if let Some(failed) = input.failed_try {
        return Some(of_try(failed, &about, tr));
    }
    if let Some(job) = failed_job(downloads, &detail.namespace) {
        return Some(of_job(job, &about, downloads, tr));
    }
    if has_lost_track(detail) {
        let lost = || standing(tr.t(page::LOST_TRACK), NoticeSource::LostTrack);
        return of_main_run(detail, input.closed_runs, tr).or_else(|| Some(lost()));
    }
    if downloads.active_job(&detail.namespace).is_some() {
        return None;
    }
    of_run(detail, input.closed_runs, tr)
}
