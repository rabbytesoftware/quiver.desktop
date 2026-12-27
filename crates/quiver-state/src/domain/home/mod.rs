mod home_shelf;

pub use home_shelf::HomeShelf;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Home {
    pub shelves: Vec<HomeShelf>,
    pub refreshing: bool,
}

impl Home {
    pub fn is_incomplete(&self) -> bool {
        let was_never_filled = |shelf: &HomeShelf| shelf.refreshed_at.is_none();
        self.refreshing || self.shelves.iter().any(was_never_filled)
    }
}
