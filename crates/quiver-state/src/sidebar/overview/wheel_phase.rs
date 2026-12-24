#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelPhase {
    Began,
    Moved,
    Ended,
}
