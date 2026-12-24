use std::fmt::Write;

use gpui::SharedString;

pub(crate) const SIDE: usize = 5;
pub(crate) const VIEW: usize = 30;
const PITCH: usize = 6;
const FIRST: usize = 3;
const FOLDER: &str = "dots/";
const SUFFIX: &str = ".svg";
const HEXADECIMAL: u32 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct DotMask(u32);

impl DotMask {
    pub(crate) fn add(
        &mut self,
        row: usize,
        column: usize,
    ) {
        self.0 |= 1 << (row * SIDE + column);
    }

    pub(crate) fn path(self) -> SharedString {
        format!("{FOLDER}{:x}{SUFFIX}", self.0).into()
    }

    fn holds(
        self,
        row: usize,
        column: usize,
    ) -> bool {
        self.0 >> (row * SIDE + column) & 1 == 1
    }
}

pub(crate) fn centre(index: usize) -> usize {
    FIRST + PITCH * index
}

pub(crate) fn svg(path: &str) -> Option<String> {
    let bits = path.strip_prefix(FOLDER)?.strip_suffix(SUFFIX)?;
    let mask = DotMask(u32::from_str_radix(bits, HEXADECIMAL).ok()?);
    let mut svg =
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {VIEW} {VIEW}">"#);
    let cells = (0..SIDE).flat_map(|row| (0..SIDE).map(move |column| (row, column)));
    for (row, column) in cells.filter(|(row, column)| mask.holds(*row, *column)) {
        let (x, y) = (centre(column), centre(row));
        write!(svg, r#"<circle cx="{x}" cy="{y}" r="2"/>"#).ok()?;
    }
    svg.push_str("</svg>");
    Some(svg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mask_is_drawn_from_its_own_path() {
        let mut mask = DotMask::default();
        mask.add(0, 1);
        mask.add(4, 4);
        let drawn = svg(&mask.path()).unwrap();
        assert_eq!(drawn.matches("<circle").count(), 2);
        assert!(drawn.contains(r#"cx="9" cy="3""#));
        assert!(drawn.contains(r#"cx="27" cy="27""#));
    }

    #[test]
    fn another_path_is_not_a_mask() {
        assert_eq!(svg("icons/regular/gear.svg"), None);
        assert_eq!(svg("dots/zz.svg"), None);
    }
}
