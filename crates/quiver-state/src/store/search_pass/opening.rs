pub(super) struct Opening {
    pub(super) generation: u64,
    pub(super) path: String,
    pub(super) reconnects: u32,
}

impl Opening {
    pub(super) fn again(self) -> Self {
        Self {
            reconnects: self.reconnects + 1,
            ..self
        }
    }
}
