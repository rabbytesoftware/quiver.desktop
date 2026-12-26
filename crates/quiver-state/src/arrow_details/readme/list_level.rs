use super::ItemMark;

pub(super) struct ListLevel {
    pub indent: usize,
    pub last_number: Option<usize>,
}

impl ListLevel {
    pub fn count(
        &mut self,
        mark: &ItemMark,
    ) {
        self.last_number = match mark {
            ItemMark::Number(written) => Some(self.last_number.map_or(*written, |last| last + 1)),
            ItemMark::Bullet | ItemMark::Box => None,
        };
    }
}
