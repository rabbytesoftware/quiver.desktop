mod home_shelf;

pub use home_shelf::HomeShelf;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Home {
    pub shelves: Vec<HomeShelf>,
    pub refreshing: bool,
}
