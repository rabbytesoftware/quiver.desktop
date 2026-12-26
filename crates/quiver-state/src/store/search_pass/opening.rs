pub(super) struct Opening {
    pub(super) generation: u64,
    pub(super) path: String,
    pub(super) os: String,
    pub(super) reconnects: u32,
}

impl Opening {
    pub(super) fn address(&self) -> String {
        format!("{}?os={}", self.path, self.os)
    }

    pub(super) fn again(self) -> Self {
        Self {
            reconnects: self.reconnects + 1,
            ..self
        }
    }
}
