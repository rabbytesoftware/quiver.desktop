#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct ReadMoment {
    pub status: u64,
    pub epoch: usize,
}
