use serde::Deserialize;

use super::HomeShelfDto;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HomeDto {
    #[serde(default)]
    pub shelves: Option<Vec<HomeShelfDto>>,
    #[serde(default)]
    pub refreshing: Option<bool>,
}
