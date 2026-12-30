use serde::Deserialize;

use crate::dto::search::SearchResultDto;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HomeShelfDto {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub refreshed_at: Option<String>,
    #[serde(default)]
    pub arrows: Option<Vec<SearchResultDto>>,
}
