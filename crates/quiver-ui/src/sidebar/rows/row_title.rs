use gpui::prelude::*;
use gpui::{AnyElement, SharedString};

use crate::sidebar::rows::row_field::RowField;
use crate::text::cut_text::CutText;

pub enum RowTitle {
    Name(SharedString),
    Field(RowField),
}

impl RowTitle {
    pub(super) fn into_element(self) -> AnyElement {
        match self {
            Self::Name(name) => CutText::new(name).into_any_element(),
            Self::Field(field) => field.into_any_element(),
        }
    }
}

impl<T: Into<SharedString>> From<T> for RowTitle {
    fn from(name: T) -> Self {
        Self::Name(name.into())
    }
}

impl From<RowField> for RowTitle {
    fn from(field: RowField) -> Self {
        Self::Field(field)
    }
}
