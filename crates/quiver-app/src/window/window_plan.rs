use std::sync::Arc;

use quiver_platform::window::WindowSpec;

use super::{Backing, WindowMemory};
use crate::services::EmbeddedPages;

pub struct WindowPlan {
    pub spec: &'static WindowSpec,
    pub title: String,
    pub header: f32,
    pub memory: WindowMemory,
    pub backing: Backing,
    pub pages: Option<Arc<EmbeddedPages>>,
}
