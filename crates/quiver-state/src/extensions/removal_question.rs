use crate::arrow_details::removal::Removal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovalQuestion {
    pub removal: Removal,
    pub arrow: String,
    pub extensions: Vec<String>,
}

impl RemovalQuestion {
    pub fn is_needed(&self) -> bool {
        self.removal == Removal::RemoveFromLibrary || !self.extensions.is_empty()
    }
}
