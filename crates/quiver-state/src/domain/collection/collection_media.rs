use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionMedia {
    pub icon: Option<String>,
    pub banner: Option<String>,
}
