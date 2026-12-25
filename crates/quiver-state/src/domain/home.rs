use super::search::SearchEntry;

#[derive(Debug, Clone, PartialEq)]
pub struct HomeShelf {
    pub id: String,
    pub title: String,
    pub refreshed_at: Option<String>,
    pub arrows: Vec<SearchEntry>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Home {
    pub shelves: Vec<HomeShelf>,
    pub refreshing: bool,
}
