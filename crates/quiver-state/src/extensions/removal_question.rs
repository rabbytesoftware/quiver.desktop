#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemovalQuestion {
    pub arrow: String,
    pub extensions: Vec<String>,
}

impl RemovalQuestion {
    pub fn is_needed(&self) -> bool {
        !self.extensions.is_empty()
    }
}
