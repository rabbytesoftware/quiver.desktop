#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tally {
    pub refused: usize,
    pub excused: usize,
    pub failed: usize,
    pub unnamed: usize,
}

impl Tally {
    pub fn untold_of(
        self,
        running: usize,
    ) -> usize {
        running
            .min(self.excused + self.failed)
            .saturating_sub(self.unnamed)
    }
}
