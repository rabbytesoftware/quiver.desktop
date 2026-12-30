use std::sync::Arc;

use gpui::RenderImage;

#[derive(Debug, Clone)]
pub(crate) struct DrawnRaster {
    pub image: Arc<RenderImage>,
    pub file_weight: usize,
}
