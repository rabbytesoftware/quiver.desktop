use crate::domain::SearchEntry;

#[derive(Clone, PartialEq, Debug)]
pub struct PopularShelf {
    pub hero: Option<SearchEntry>,
    pub preview: Vec<SearchEntry>,
    pub loaded: usize,
    pub categories: Vec<String>,
}
