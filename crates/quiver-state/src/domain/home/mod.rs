mod home_shelf;

pub use home_shelf::HomeShelf;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Home {
    pub shelves: Vec<HomeShelf>,
    pub refreshing: bool,
}

impl Home {
    pub fn is_filling(&self) -> bool {
        let has_unfilled = |shelf: &HomeShelf| shelf.refreshed_at.is_none();
        self.refreshing || self.shelves.iter().any(has_unfilled)
    }
}
