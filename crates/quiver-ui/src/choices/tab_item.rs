use gpui::SharedString;

pub struct TabItem {
    pub(crate) label: SharedString,
    pub(crate) count: Option<usize>,
}

impl TabItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            count: None,
        }
    }

    pub fn count(
        mut self,
        count: usize,
    ) -> Self {
        self.count = Some(count);
        self
    }
}
