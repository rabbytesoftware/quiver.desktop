use super::embedded::ParentHandle;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelperArgs {
    pub url: String,
    pub title: String,
    pub parent: ParentHandle,
}
