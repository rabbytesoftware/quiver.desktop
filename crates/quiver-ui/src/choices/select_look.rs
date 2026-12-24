use gpui::FontWeight;
use quiver_theme::FontFamily;

use crate::choices::select_shape::SelectShape;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectLook {
    #[default]
    Setting,
    Dialog,
    Version,
}

impl SelectLook {
    pub(crate) fn shape(self) -> SelectShape {
        match self {
            Self::Setting => SelectShape {
                height: 36.0,
                min_width: 170.0,
                left: 14.0,
                right: 34.0,
                caret: 12.0,
                text: 13.0,
                weight: FontWeight::SEMIBOLD,
                family: FontFamily::Sans,
            },
            Self::Dialog => SelectShape {
                height: 32.0,
                min_width: 128.0,
                left: 12.0,
                right: 32.0,
                caret: 10.0,
                text: 13.0,
                weight: FontWeight::MEDIUM,
                family: FontFamily::Sans,
            },
            Self::Version => SelectShape {
                height: 28.0,
                min_width: 0.0,
                left: 10.0,
                right: 26.0,
                caret: 10.0,
                text: 12.0,
                weight: FontWeight::MEDIUM,
                family: FontFamily::Mono,
            },
        }
    }
}
