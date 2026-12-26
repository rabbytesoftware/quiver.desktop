use serde::{Deserialize, Serialize};

use super::SurfaceMode;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArrowSurface {
    pub mode: SurfaceMode,
    pub path: String,
    pub ready: bool,
}
