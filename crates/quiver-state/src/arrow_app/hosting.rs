use std::collections::BTreeMap;

use super::hosted::Hosted;
use super::{ClosedWindow, CoreView, WindowCommand};
use crate::arrow_details::banner::EXECUTE;
use crate::arrow_details::invoke::{StartAnswer, StartRequest};
use crate::domain::{ArrowEntry, ArrowState};
use crate::Result;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArrowWindowsState {
    arrows: BTreeMap<String, Hosted>,
}

fn is_running(entry: Option<&ArrowEntry>) -> bool {
    entry.is_some_and(|entry| entry.state == ArrowState::Running)
}

fn answers(entry: Option<&ArrowEntry>) -> bool {
    entry
        .and_then(|entry| entry.active_run.as_ref())
        .and_then(|run| run.surface.as_ref())
        .is_some_and(|surface| surface.ready)
}

fn next(
    hosted: Hosted,
    entry: Option<&ArrowEntry>,
) -> Option<Hosted> {
    match (hosted, is_running(entry), answers(entry)) {
        (Hosted::Open, true, _) | (_, true, true) => Some(Hosted::Open),
        (_, true, false) => Some(Hosted::Running),
        (Hosted::Starting, false, _) => Some(Hosted::Starting),
        (Hosted::Running | Hosted::Open, false, _) => None,
    }
}

fn command(
    arrow: &str,
    before: Hosted,
    after: Option<Hosted>,
) -> Option<WindowCommand> {
    match (before, after) {
        (Hosted::Starting | Hosted::Running, Some(Hosted::Open)) => {
            Some(WindowCommand::Open(arrow.into()))
        }
        (Hosted::Open, None) => Some(WindowCommand::Close(arrow.into())),
        _ => None,
    }
}

fn opens_a_window(request: &StartRequest) -> bool {
    request.action.method() == Some(EXECUTE)
}

fn was_sent(answer: &Result<StartAnswer>) -> bool {
    matches!(answer, Ok(StartAnswer::Sent | StartAnswer::UnderWay))
}

impl ArrowWindowsState {
    pub fn start_asked(
        &mut self,
        request: &StartRequest,
    ) {
        if opens_a_window(request) {
            let arrow = request.namespace.clone();
            self.arrows.entry(arrow).or_insert(Hosted::Starting);
        }
    }

    pub fn start_answered(
        &mut self,
        request: &StartRequest,
        answer: &Result<StartAnswer>,
        host: &str,
    ) {
        let is_awaited = was_sent(answer) && request.host == host;
        if is_awaited || !opens_a_window(request) {
            return;
        }
        self.arrows
            .retain(|arrow, hosted| *arrow != request.namespace || *hosted == Hosted::Open);
    }

    pub fn can_open(
        core: &CoreView,
        arrow: &str,
    ) -> bool {
        answers(core.entry(arrow))
    }

    pub fn open_own_window(
        &mut self,
        core: &CoreView,
        arrow: &str,
    ) -> Option<WindowCommand> {
        if self.arrows.get(arrow) == Some(&Hosted::Open) {
            return Some(WindowCommand::BringForward(arrow.into()));
        }
        if !Self::can_open(core, arrow) {
            return None;
        }
        self.arrows.insert(arrow.into(), Hosted::Open);
        Some(WindowCommand::Open(arrow.into()))
    }

    pub fn follow(
        &mut self,
        core: &CoreView,
    ) -> Vec<WindowCommand> {
        if *core == CoreView::Away {
            return Vec::new();
        }
        let mut commands = Vec::new();
        self.arrows.retain(|arrow, hosted| {
            let after = next(*hosted, core.entry(arrow));
            commands.extend(command(arrow, *hosted, after));
            *hosted = after.unwrap_or(*hosted);
            after.is_some()
        });
        commands
    }

    pub fn closed_by_person(
        &mut self,
        core: &CoreView,
        arrow: &str,
    ) -> ClosedWindow {
        self.arrows.remove(arrow);
        match is_running(core.entry(arrow)) {
            true => ClosedWindow::StopArrow,
            false => ClosedWindow::OnlyClosed,
        }
    }

    pub fn quit(&mut self) -> Vec<WindowCommand> {
        std::mem::take(&mut self.arrows)
            .into_iter()
            .filter(|(_, hosted)| *hosted == Hosted::Open)
            .map(|(arrow, _)| WindowCommand::Close(arrow))
            .collect()
    }
}

#[cfg(test)]
mod tests;
