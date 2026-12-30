use std::ops::Range;

pub type LetterAround = fn(&str, usize) -> Range<usize>;
