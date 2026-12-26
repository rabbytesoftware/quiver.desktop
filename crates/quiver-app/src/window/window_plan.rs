use std::rc::Rc;
use std::sync::Arc;

use quiver_platform::presence::Comeback;
use quiver_platform::window::WindowSpec;
use quiver_theme::gradient::Backing;

use super::WindowMemory;
use crate::services::EmbeddedPages;

pub struct WindowPlan {
    pub spec: &'static WindowSpec,
    pub title: String,
    pub header: f32,
    pub memory: WindowMemory,
    pub backing: Backing,
    pub pages: Option<Arc<EmbeddedPages>>,
    pub on_comeback: Rc<dyn Fn(Comeback)>,
}
