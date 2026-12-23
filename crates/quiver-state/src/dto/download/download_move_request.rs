use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DownloadMoveRequestDto {
    pub position: u32,
}
