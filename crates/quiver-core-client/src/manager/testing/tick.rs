#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::manager) enum Tick {
    Usual,
    AfterSleep,
    BeforeSleep,
}
