use std::sync::Arc;

use gpui::{FontFeatures, Styled};

const TABULAR: &str = "tnum";

pub trait Tabular: Styled + Sized {
    fn tabular_numbers(mut self) -> Self {
        let features = FontFeatures(Arc::new(vec![(TABULAR.into(), 1)]));
        self.text_style()
            .get_or_insert_with(Default::default)
            .font_features = Some(features);
        self
    }
}

impl<E: Styled> Tabular for E {}
