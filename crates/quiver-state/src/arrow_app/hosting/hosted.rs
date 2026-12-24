use super::phase::Phase;
use super::seen::Seen;
use crate::arrow_app::WindowCommand;
use crate::arrow_details::banner::STOP;
use crate::domain::{ArrowEntry, ArrowState, LastReturn, Outcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Hosted {
    pub phase: Phase,
    pub has_window: bool,
    return_before: Option<LastReturn>,
}

fn last_return(entry: Option<&ArrowEntry>) -> Option<LastReturn> {
    entry.and_then(|entry| entry.last_return.clone())
}

fn is_failed_stop(last: &LastReturn) -> bool {
    last.outcome == Outcome::Failed && last.method.trim_start_matches('_') == STOP
}

impl Hosted {
    pub fn asked(entry: Option<&ArrowEntry>) -> Self {
        Self {
            phase: Phase::Asked,
            has_window: false,
            return_before: last_return(entry),
        }
    }

    pub fn open() -> Self {
        Self {
            phase: Phase::Open,
            has_window: true,
            return_before: None,
        }
    }

    pub fn restart(
        &mut self,
        entry: Option<&ArrowEntry>,
    ) {
        self.phase = Phase::OldRun;
        self.return_before = last_return(entry);
    }

    pub fn sent(&mut self) {
        if matches!(self.phase, Phase::OldRun | Phase::Closed) {
            self.phase = Phase::Asked;
        }
    }

    pub fn lose_window(
        &mut self,
        entry: Option<&ArrowEntry>,
    ) {
        self.phase = Phase::Closed;
        self.has_window = false;
        self.return_before = last_return(entry);
    }

    pub fn waits_for_its_window(&self) -> bool {
        !self.has_window && self.phase.is_starting()
    }

    fn runs_on(
        &self,
        entry: Option<&ArrowEntry>,
    ) -> bool {
        let is_running = entry.is_some_and(|entry| entry.state == ArrowState::Running);
        let last = last_return(entry);
        let has_failed = last.as_ref().is_some_and(is_failed_stop) && last != self.return_before;
        is_running && has_failed
    }

    pub fn after(
        &self,
        entry: Option<&ArrowEntry>,
    ) -> Option<Self> {
        match self.phase {
            Phase::Closed if self.runs_on(entry) => return None,
            Phase::OldRun | Phase::Asked if self.runs_on(entry) => return Some(self.clone()),
            _ => {}
        }
        let seen = Seen::of(entry, self.return_before.as_ref());
        let phase = self.phase.after(seen)?;
        Some(Self {
            phase,
            has_window: self.has_window || phase == Phase::Open,
            ..self.clone()
        })
    }

    pub fn command(
        &self,
        arrow: &str,
        after: Option<&Self>,
    ) -> Option<WindowCommand> {
        let arrow = arrow.to_owned();
        let opens = after.is_some_and(|after| after.phase == Phase::Open);
        match (after.is_none(), opens && self.phase != Phase::Open) {
            (true, _) if self.has_window => Some(WindowCommand::Close(arrow)),
            (_, true) if self.has_window => Some(WindowCommand::Reload(arrow)),
            (_, true) => Some(WindowCommand::Open(arrow)),
            _ => None,
        }
    }
}
