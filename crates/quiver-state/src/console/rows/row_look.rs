#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowLook {
    Plain,
    Warning,
    Error,
    Command,
}
