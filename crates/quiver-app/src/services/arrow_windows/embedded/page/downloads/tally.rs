#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tally {
    pub refused: usize,
    pub excused: usize,
    pub failed: usize,
}
