#[derive(Clone, Copy)]
pub(super) struct Opened {
    pub line: u64,
    pub before: Option<u64>,
}
