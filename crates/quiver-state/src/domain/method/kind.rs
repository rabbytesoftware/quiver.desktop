#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MethodKind {
    #[default]
    Lifecycle,
    Custom,
}

impl MethodKind {
    pub fn parse(wire: &str) -> Option<Self> {
        match wire {
            "lifecycle" => Some(Self::Lifecycle),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}
