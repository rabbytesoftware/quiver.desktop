#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Support {
    #[default]
    Unknown,
    Supported,
    Unsupported,
}
