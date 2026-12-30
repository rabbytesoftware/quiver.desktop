use crate::library::ListedArrow;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct PopularShelf {
    pub hero: Option<ListedArrow>,
    pub preview: Vec<ListedArrow>,
    pub categories: Vec<String>,
}
