use crate::domain::search::SearchEntry;

#[derive(Debug, Clone, PartialEq)]
pub struct HomeShelf {
    pub id: String,
    pub title: String,
    pub refreshed_at: Option<String>,
    pub arrows: Vec<SearchEntry>,
}
