use std::collections::BTreeSet;

use super::because::because;
use super::{NoticeSource, PageNotice};
use crate::arrow_details::banner::{Action, EXECUTE, INSTALL, STOP, UNINSTALL, UPDATE};
use crate::arrow_details::run_failure::reason_of;
use crate::arrow_details::tries::{ClosedRun, Tried};
use crate::domain::{ArrowDetail, ArrowState, LastReturn, Outcome};
use crate::i18n::en::arrow_page::page;
use crate::i18n::{Params, Translator};

fn line(
    last: &LastReturn,
    name: &str,
    tr: &Translator,
) -> String {
    let tried = match last.method_name() {
        EXECUTE => {
            return tr.t_with(page::RUN_FAILED, &Params::new().with("name", name));
        }
        INSTALL => Tried::Action(Action::Install),
        UPDATE => Tried::Action(Action::Update),
        STOP => Tried::Action(Action::Stop),
        UNINSTALL => Tried::Uninstall,
        custom => Tried::Action(Action::Run(custom.into())),
    };
    tried.failed_line(name, tr)
}

fn is_about_now(
    detail: &ArrowDetail,
    last: &LastReturn,
) -> bool {
    let is_stop = last.method_name() == STOP;
    match detail.state {
        ArrowState::Running => is_stop,
        _ => detail.active_run.is_none(),
    }
}

pub(super) fn of_run(
    detail: &ArrowDetail,
    closed: &BTreeSet<ClosedRun>,
    tr: &Translator,
) -> Option<PageNotice> {
    let main = detail.last_return.as_ref();
    let beside = detail.last_side_return.as_ref();
    let last = [
        main.filter(|last| is_about_now(detail, last)),
        beside.filter(|_| detail.side_run.is_none()),
    ]
    .into_iter()
    .flatten()
    .filter(|last| last.outcome == Outcome::Failed)
    .find(|last| !closed.contains(&ClosedRun::of(last)))?;
    Some(PageNotice {
        line: because(line(last, &detail.name, tr), reason_of(last), tr),
        source: NoticeSource::Run(ClosedRun::of(last)),
        action: None,
    })
}
