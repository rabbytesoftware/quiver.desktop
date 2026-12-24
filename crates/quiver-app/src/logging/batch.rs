#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Batch {
    pub lines: Vec<String>,
    pub missing: usize,
}
