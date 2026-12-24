#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Wanted {
    pub host: String,
    pub identity: String,
    pub epoch: usize,
}

impl Wanted {
    pub(super) fn is_same_arrow(
        &self,
        other: &Self,
    ) -> bool {
        self.host == other.host && self.identity == other.identity
    }
}
