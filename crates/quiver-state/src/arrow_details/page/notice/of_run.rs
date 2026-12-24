use std::collections::BTreeSet;

use super::said::Said;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::banner::{Action, EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use crate::arrow_details::run_failure::reason_of;
use crate::arrow_details::tries::{ClosedRun, Tried};
use crate::domain::{ArrowDetail, ArrowState, LastReturn, Outcome};
use crate::i18n::Translator;

fn said(
    last: &LastReturn,
    name: &str,
    tr: &Translator,
) -> Said {
    let tried = match last.method_name() {
        EXECUTE => {
            return Said::of_the_run(name, tr);
        }
        INSTALL => Tried::Action(Action::Install),
        UPDATE => Tried::Action(Action::Update),
        STOP => Tried::Action(Action::Stop),
        UNINSTALL => Tried::Uninstall,
        custom => Tried::Action(Action::Run(custom.into())),
    };
    Said::of_a_try(&tried, name, tr)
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

fn failure_of(
    last: &LastReturn,
    detail: &ArrowDetail,
    tr: &Translator,
) -> PageNotice {
    let said = said(last, &detail.name, tr).because(reason_of(last).as_deref(), tr);
    PageNotice {
        line: said.line,
        short: said.short,
        source: NoticeSource::Run(ClosedRun::of(last)),
        action: None,
    }
}

fn is_told(
    last: &LastReturn,
    closed: &BTreeSet<ClosedRun>,
) -> bool {
    last.outcome == Outcome::Failed && !closed.contains(&ClosedRun::of(last))
}

pub(super) fn of_main_run(
    detail: &ArrowDetail,
    closed: &BTreeSet<ClosedRun>,
    tr: &Translator,
) -> Option<PageNotice> {
    let last = detail.last_return.as_ref();
    let last = last.filter(|last| is_about_now(detail, last) && is_told(last, closed))?;
    Some(failure_of(last, detail, tr))
}

pub(super) fn of_run(
    detail: &ArrowDetail,
    closed: &BTreeSet<ClosedRun>,
    tr: &Translator,
) -> Option<PageNotice> {
    let beside = detail.last_side_return.as_ref();
    let beside = beside.filter(|last| detail.side_run.is_none() && is_told(last, closed));
    of_main_run(detail, closed, tr).or_else(|| Some(failure_of(beside?, detail, tr)))
}
