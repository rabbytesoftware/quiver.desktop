#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AvailableVersion {
    Unknown,
    UpToDate,
    Ahead(String),
}
