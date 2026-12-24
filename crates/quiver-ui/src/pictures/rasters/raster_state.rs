use std::sync::Arc;

use gpui::RenderImage;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum RasterState {
    Met,
    Asked,
    Drawn(Arc<RenderImage>),
    Failed,
}

impl RasterState {
    pub(super) fn takes_room(&self) -> bool {
        matches!(self, Self::Asked | Self::Drawn(_))
    }
}
