use gpui::SharedString;

pub struct TabItem {
    pub(crate) label: SharedString,
    pub(crate) count: Option<usize>,
    pub(crate) id: Option<SharedString>,
}

impl TabItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            count: None,
            id: None,
        }
    }

    pub fn count(
        mut self,
        count: usize,
    ) -> Self {
        self.count = Some(count);
        self
    }

    pub fn id(
        mut self,
        id: impl Into<SharedString>,
    ) -> Self {
        self.id = Some(id.into());
        self
    }
}
