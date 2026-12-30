mod because;
mod failed_work;
mod notice_source;
mod of_run;
mod page_notice;
mod said;

use std::collections::BTreeSet;

pub use notice_source::NoticeSource;
pub use page_notice::PageNotice;

use self::of_run::{failure_of, is_told, of_main_run, of_run};
use super::PageInput;
use crate::arrow_details::banner::{EXECUTE, INSTALL, UPDATE};
use crate::arrow_details::platform::platform_name;
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{ActiveRun, ArrowDetail, ArrowEntry, ArrowState};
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
    }
}

pub(in crate::arrow_details) fn notice_of_a_row(
    entry: &ArrowEntry,
    closed: &BTreeSet<ClosedRun>,
    downloads: &HostDownloads,
    tr: &Translator,
) -> Option<PageNotice> {
    let last = entry.last_return.as_ref();
    let last = last.filter(|last| matches!(last.method_name(), INSTALL | UPDATE))?;
    let is_busy = downloads.active_job(&entry.namespace).is_some();
    let is_told = !is_busy && is_told(last, closed, downloads);
    is_told.then(|| failure_of(last, &entry.name, downloads, tr))
}

pub(super) fn notice(
    input: &PageInput<'_>,
    tr: &Translator,
) -> Option<PageNotice> {
    let (detail, downloads) = (input.detail, input.downloads);
    if has_lost_track(detail) {
        let lost = || standing(tr.t(page::LOST_TRACK), NoticeSource::LostTrack);
        return of_main_run(input, tr).or_else(|| Some(lost()));
    }
    if downloads.active_job(&detail.namespace).is_some() {
        return None;
    }
    of_run(input, tr)
}
