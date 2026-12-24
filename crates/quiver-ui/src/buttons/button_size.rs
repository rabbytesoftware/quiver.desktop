use gpui::FontWeight;

use crate::buttons::button_metrics::ButtonMetrics;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Small,
    Row,
    BesideAHeading,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    pub(crate) fn metrics(self) -> ButtonMetrics {
        let [height, padding, text] = match self {
            Self::Small => [28.0, 11.0, 12.0],
            Self::Row => [32.0, 14.0, 13.0],
            Self::BesideAHeading => [28.0, 12.0, 12.5],
            Self::Medium => [36.0, 16.0, 13.0],
            Self::Large => [44.0, 22.0, 14.0],
        };
        let weight = match self {
            Self::BesideAHeading => FontWeight::MEDIUM,
            Self::Small | Self::Row | Self::Medium | Self::Large => FontWeight::SEMIBOLD,
        };
        ButtonMetrics {
            height,
            padding,
            text,
            weight,
        }
    }
}
