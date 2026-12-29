use std::collections::BTreeSet;

use super::failed_work::FailedWork;
use super::said::Said;
use super::{NoticeSource, PageInput, PageNotice};
use crate::arrow_details::banner::{EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use crate::arrow_details::tries::ClosedRun;
use crate::domain::{ArrowDetail, ArrowState, DownloadVerb, LastReturn, Outcome};
use crate::downloads::HostDownloads;
use crate::i18n::Translator;

fn failed_work<'a>(
    last: &'a LastReturn,
    downloads: &HostDownloads,
) -> FailedWork<'a> {
    match last.method_name() {
        EXECUTE => FailedWork::LastRun,
        INSTALL => FailedWork::Install,
        UPDATE if downloads.verb_of(last) == Some(DownloadVerb::Switch) => FailedWork::Switch,
        UPDATE => FailedWork::Update,
        STOP => FailedWork::Stop,
        UNINSTALL => FailedWork::Uninstall,
        custom => FailedWork::Run(custom),
    }
}

fn is_about_now(
    detail: &ArrowDetail,
    last: &LastReturn,
) -> bool {
    let is_stop = last.method_name() == STOP;
    match detail.state {
        ArrowState::Running | ArrowState::Detached => is_stop,
        _ => detail.active_run.is_none(),
    }
}

pub(super) fn failure_of(
    last: &LastReturn,
    name: &str,
    downloads: &HostDownloads,
    tr: &Translator,
) -> PageNotice {
    let said = Said::of(failed_work(last, downloads), name, tr);
    let said = said.because(downloads.printed.reason_of(last).as_deref(), tr);
    PageNotice {
        line: said.line,
        short: said.short,
        source: NoticeSource::Run(ClosedRun::of(last)),
    }
}

pub(super) fn is_told(
    last: &LastReturn,
    closed: &BTreeSet<ClosedRun>,
    downloads: &HostDownloads,
) -> bool {
    let is_open = !closed.contains(&ClosedRun::of(last));
    last.outcome == Outcome::Failed && is_open && !downloads.awaits_reason_of(last)
}

pub(super) fn of_main_run(
    input: &PageInput<'_>,
    tr: &Translator,
) -> Option<PageNotice> {
    let detail = input.detail;
    let last = detail.last_return.as_ref();
    let last = last.filter(|last| {
        is_about_now(detail, last) && is_told(last, input.closed_runs, input.downloads)
    })?;
    Some(failure_of(last, &detail.name, input.downloads, tr))
}

pub(super) fn of_run(
    input: &PageInput<'_>,
    tr: &Translator,
) -> Option<PageNotice> {
    let detail = input.detail;
    let beside = detail.last_beside_return.as_ref();
    let beside = beside.filter(|last| {
        detail.beside_run.is_none() && is_told(last, input.closed_runs, input.downloads)
    });
    let of_beside = || Some(failure_of(beside?, &detail.name, input.downloads, tr));
    of_main_run(input, tr).or_else(of_beside)
}
