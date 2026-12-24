use crate::arrow_details::banner::EXECUTE;
use crate::domain::{ArrowEntry, ArrowState, LastReturn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Seen {
    Stopped,
    Running,
    Answering,
    Ended,
}

fn is_of_a_run(last: &LastReturn) -> bool {
    last.method.trim_start_matches('_') == EXECUTE
}

pub(super) fn answers(entry: &ArrowEntry) -> bool {
    let run = entry.active_run.as_ref();
    let surface = run.and_then(|run| run.surface.as_ref());
    entry.state == ArrowState::Running && surface.is_some_and(|surface| surface.ready)
}

impl Seen {
    pub fn of(
        entry: Option<&ArrowEntry>,
        return_before: Option<&LastReturn>,
    ) -> Self {
        let Some(entry) = entry else {
            return Self::Ended;
        };
        if answers(entry) {
            return Self::Answering;
        }
        if entry.state == ArrowState::Running {
            return Self::Running;
        }
        let last = entry.last_return.as_ref();
        match last.is_some_and(is_of_a_run) && last != return_before {
            true => Self::Ended,
            false => Self::Stopped,
        }
    }
}
