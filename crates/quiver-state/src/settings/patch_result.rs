use super::Rejection;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PatchResult {
    pub applied: Vec<String>,
    pub rejected: Vec<Rejection>,
}
