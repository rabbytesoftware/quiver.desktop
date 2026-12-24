#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn parse(
        size: &str,
        place: &str,
    ) -> Option<Self> {
        let (width, height) = size.split_once('+')?.0.split_once('x')?;
        let (x, y) = place.trim_start_matches('+').split_once('+')?;
        Some(Self {
            x: x.parse().ok()?,
            y: y.parse().ok()?,
            width: width.parse().ok()?,
            height: height.parse().ok()?,
        })
    }
}
