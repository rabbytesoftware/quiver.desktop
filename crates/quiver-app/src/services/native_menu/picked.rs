#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picked {
    Item(usize),
    Dismissed,
    Unavailable,
}
