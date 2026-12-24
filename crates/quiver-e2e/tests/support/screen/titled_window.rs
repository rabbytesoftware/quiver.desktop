use super::rect::Rect;
use super::tree::Tree;

const PAGE_AT_LEAST: i32 = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitledWindow {
    pub id: u32,
    pub rect: Rect,
    pub pages: Vec<Rect>,
}

impl TitledWindow {
    pub fn of(
        tree: &Tree,
        window: u32,
    ) -> Option<Self> {
        let below = tree.children(window).into_iter();
        Some(Self {
            id: window,
            rect: shown_page(tree, window)?,
            pages: below.filter_map(|page| shown_page(tree, page)).collect(),
        })
    }
}

fn shown_page(
    tree: &Tree,
    window: u32,
) -> Option<Rect> {
    let rect = tree.rect(window)?;
    let can_be_a_page = rect.width >= PAGE_AT_LEAST && rect.height >= PAGE_AT_LEAST;
    (can_be_a_page && tree.is_viewable(window)).then_some(rect)
}
