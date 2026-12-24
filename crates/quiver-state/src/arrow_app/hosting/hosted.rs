use super::phase::Phase;
use super::seen::Seen;
use crate::arrow_app::WindowCommand;
use crate::domain::{ArrowEntry, LastReturn};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Hosted {
    pub phase: Phase,
    pub has_window: bool,
    return_before: Option<LastReturn>,
}

fn last_return(entry: Option<&ArrowEntry>) -> Option<LastReturn> {
    entry.and_then(|entry| entry.last_return.clone())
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

    pub fn lose_window(&mut self) {
        self.phase = Phase::Closed;
        self.has_window = false;
    }

    pub fn after(
        &self,
        entry: Option<&ArrowEntry>,
    ) -> Option<Self> {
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
