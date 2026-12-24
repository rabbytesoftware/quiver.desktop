use crate::domain::LOCAL_CONNECTION_ID;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostState {
    pub id: String,
    pub platform: Option<String>,
}

impl Default for HostState {
    fn default() -> Self {
        Self {
            id: LOCAL_CONNECTION_ID.into(),
            platform: None,
        }
    }
}
