#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowsChange {
    Anew { count: usize },
    Moved { dropped: usize, added: usize },
}
