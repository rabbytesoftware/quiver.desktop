#[derive(Default)]
pub(super) struct Reseed {
    pending: bool,
    again: bool,
}

impl Reseed {
    pub(super) fn is_the_first(&mut self) -> bool {
        self.again = self.pending;
        !std::mem::replace(&mut self.pending, true)
    }

    pub(super) fn take_the_next(&mut self) -> bool {
        self.pending = std::mem::take(&mut self.again);
        self.pending
    }

    pub(super) fn stop(&mut self) {
        *self = Self::default();
    }
}
