use crate::color::Color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Flat(Color),
    Gradient([Color; 6]),
}
