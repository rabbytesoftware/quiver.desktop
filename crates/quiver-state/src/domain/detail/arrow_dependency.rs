use super::DependencyType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrowDependency {
    pub namespace: String,
    pub dep_type: DependencyType,
}
