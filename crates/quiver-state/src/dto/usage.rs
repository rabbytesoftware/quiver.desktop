use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UsageDto {
    pub bytes: u64,
    pub files: u64,
    pub measured_at: String,
}
