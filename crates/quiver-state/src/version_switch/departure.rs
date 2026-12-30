#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Departure {
    Left,
    SwitchedTo(String),
    Unclear,
}
