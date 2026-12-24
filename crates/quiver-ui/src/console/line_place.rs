#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinePlace {
    pub line: u64,
    pub piece: usize,
    pub letter: usize,
}
