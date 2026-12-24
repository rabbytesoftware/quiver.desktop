#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostAsk {
    pub host: String,
    pub(super) number: u64,
}
