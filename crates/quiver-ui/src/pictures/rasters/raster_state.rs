use std::sync::Arc;

use gpui::{DevicePixels, RenderImage, Size};

pub(super) const PIXEL: usize = 4;

#[derive(Debug, Clone)]
pub(super) enum RasterState {
    SizeSeen,
    Asked,
    Drawn(Arc<RenderImage>),
    Failed,
}

impl RasterState {
    pub(super) fn weight_at(
        &self,
        frame: Size<DevicePixels>,
    ) -> usize {
        match self {
            Self::SizeSeen | Self::Failed => 0,
            Self::Asked | Self::Drawn(_) => {
                frame.width.0 as usize * frame.height.0 as usize * PIXEL
            }
        }
    }
}
