use super::super::resolve::NamespaceTarget;
use super::SearchPath;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathStep {
    Stay,
    Discover,
    Results(SearchPath),
    Open(NamespaceTarget),
}
