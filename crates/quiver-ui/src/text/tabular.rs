use std::sync::Arc;

use gpui::{FontFeatures, Styled};

const TABULAR: &str = "tnum";

pub(super) fn tabular_features() -> FontFeatures {
    FontFeatures(Arc::new(vec![(TABULAR.into(), 1)]))
}

pub trait Tabular: Styled + Sized {
    fn tabular_numbers(mut self) -> Self {
        self.text_style()
            .get_or_insert_with(Default::default)
            .font_features = Some(tabular_features());
        self
    }
}

impl<E: Styled> Tabular for E {}
