#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageArt {
    pub namespace: String,
    pub banner: Option<String>,
    pub icon: Option<String>,
}
