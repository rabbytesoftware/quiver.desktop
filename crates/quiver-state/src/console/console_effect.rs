use super::TimerKind;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ConsoleEffect {
    FetchVersions { read: u64 },
    FetchCommands { read: u64 },
    FetchHelp { epoch: u64, read: u64 },
    OpenStream { path: String, attempt: u64 },
    CloseStream { attempt: u64 },
    StartTimer { kind: TimerKind, ms: u64 },
    CancelTimer { kind: TimerKind },
    StartExec { run: u64, line: String },
    CancelExec { run: u64 },
}
