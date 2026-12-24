#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AvailableVersion {
    Unknown,
    UpToDate,
    Ahead(String),
}

impl AvailableVersion {
    pub fn is_ahead(&self) -> bool {
        matches!(self, Self::Ahead(_))
    }
}
