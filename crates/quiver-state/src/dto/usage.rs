use serde::Deserialize;

use crate::domain::Usage;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UsageDto {
    pub bytes: u64,
    pub files: u64,
    pub measured_at: String,
}

pub fn to_usage(dto: UsageDto) -> Usage {
    Usage {
        bytes: dto.bytes,
        files: dto.files,
        measured_at: dto.measured_at,
    }
}
