use crate::library::ListedArrow;

#[derive(Clone, PartialEq, Debug)]
pub struct PopularShelf {
    pub hero: Option<ListedArrow>,
    pub preview: Vec<ListedArrow>,
    pub loaded: usize,
    pub categories: Vec<String>,
}
