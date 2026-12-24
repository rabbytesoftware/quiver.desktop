#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tally {
    pub refused: usize,
    pub excused: usize,
    pub failed: usize,
    pub told: usize,
}

impl Tally {
    pub fn held(
        &self,
        running: usize,
    ) -> usize {
        running
            .min(self.excused + self.failed)
            .saturating_sub(self.told)
    }
}
