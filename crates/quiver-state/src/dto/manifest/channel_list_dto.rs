use serde::Deserialize;

use crate::domain::ArrowChannel;

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelListDto {
    #[serde(default)]
    pub channels: Vec<ArrowChannel>,
}
