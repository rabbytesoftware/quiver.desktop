use gpui::SharedString;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuLine {
    Item(SharedString),
    Checked(SharedString),
    Separator,
}

impl MenuLine {
    pub fn item(label: impl Into<SharedString>) -> Self {
        Self::Item(label.into())
    }

    pub fn choice(
        label: impl Into<SharedString>,
        is_current: bool,
    ) -> Self {
        if is_current {
            return Self::Checked(label.into());
        }
        Self::Item(label.into())
    }
}
