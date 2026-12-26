#[derive(Debug, Clone, Copy)]
pub(super) enum Change {
    Pause,
    Resume,
    Move(usize),
    Cancel,
}
