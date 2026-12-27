pub(super) struct Opening {
    pub(super) generation: u64,
    pub(super) path: String,
    pub(super) os: Option<String>,
    pub(super) reconnects: u32,
}

impl Opening {
    pub(super) fn address(&self) -> String {
        match &self.os {
            Some(os) => format!("{}?{os}", self.path),
            None => self.path.clone(),
        }
    }

    pub(super) fn again(self) -> Self {
        Self {
            reconnects: self.reconnects + 1,
            ..self
        }
    }
}
