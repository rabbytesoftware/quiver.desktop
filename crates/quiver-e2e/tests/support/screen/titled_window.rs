use super::rect::Rect;
use super::tree_line::TreeLine;

const ONE_DEEPER: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitledWindow {
    pub id: u32,
    pub rect: Rect,
    pub pages: Vec<Rect>,
}

impl TitledWindow {
    pub fn of(
        window: &TreeLine,
        below: &[TreeLine],
    ) -> Self {
        let pages = below
            .iter()
            .take_while(|line| line.depth > window.depth)
            .filter(|line| line.depth == window.depth + ONE_DEEPER)
            .filter(|line| line.can_be_a_page() && line.is_viewable())
            .map(|line| line.rect)
            .collect();
        let digits = window.id.trim_start_matches("0x");
        Self {
            id: u32::from_str_radix(digits, 16).expect("the id of a window"),
            rect: window.rect,
            pages,
        }
    }
}
