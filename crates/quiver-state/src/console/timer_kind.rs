#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TimerKind {
    Backoff,
    Flush,
    Versions,
}
