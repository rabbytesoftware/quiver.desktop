use super::release_resolve_error_kind::ReleaseResolveErrorKind;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReleaseFailure {
    pub kind: ReleaseResolveErrorKind,
    pub detail: String,
}
