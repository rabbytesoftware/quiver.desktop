#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineLook {
    Plain,
    Warning,
    Error,
    Command,
}
