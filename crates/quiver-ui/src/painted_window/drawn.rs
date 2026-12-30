use std::sync::Arc;

use gpui::RenderImage;
use quiver_theme::gradient::Fill;

pub(super) struct Drawn {
    pub fill: Fill,
    pub shape: u32,
    pub image: Arc<RenderImage>,
}
