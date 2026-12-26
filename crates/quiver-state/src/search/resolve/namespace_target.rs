use super::TargetKind;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NamespaceTarget {
    pub kind: TargetKind,
    pub namespace: String,
}
