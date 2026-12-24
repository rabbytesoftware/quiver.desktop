use super::ArrowRow;

#[derive(Clone, Debug, PartialEq)]
pub struct FolderRow {
    pub id: String,
    pub name: String,
    pub is_open: bool,
    pub arrows: Vec<ArrowRow>,
}

impl FolderRow {
    pub fn rows_inside(&self) -> usize {
        self.arrows.iter().map(ArrowRow::rows).sum()
    }
}
