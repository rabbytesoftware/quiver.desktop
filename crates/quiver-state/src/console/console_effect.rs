use super::{CommandsFor, TimerKind};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConsoleEffect {
    FetchVersions { epoch: u64 },
    FetchCommands { epoch: u64, wanted: CommandsFor },
    OpenStream { path: String, attempt: u64 },
    CloseStream { attempt: u64 },
    StartTimer { kind: TimerKind, ms: u64 },
    CancelTimer { kind: TimerKind },
    StartExec { run: u64, line: String },
    CancelExec { run: u64 },
}
