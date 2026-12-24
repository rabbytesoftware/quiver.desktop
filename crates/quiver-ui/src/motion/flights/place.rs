use gpui::SharedString;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    exact: SharedString,
    kind: SharedString,
}

impl Place {
    pub fn new(
        exact: impl Into<SharedString>,
        kind: impl Into<SharedString>,
    ) -> Self {
        Self {
            exact: exact.into(),
            kind: kind.into(),
        }
    }

    pub(super) fn is_like(
        &self,
        other: &Self,
    ) -> bool {
        self.kind == other.kind
    }
}
