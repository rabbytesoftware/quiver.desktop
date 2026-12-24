#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::local::sidecar) enum Starter {
    Ours,
    SomebodyElse,
    Unnamed,
    Unknown,
}
