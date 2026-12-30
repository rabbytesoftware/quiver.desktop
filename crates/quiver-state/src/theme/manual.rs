use quiver_theme::gradient::SpaceTheme;
use serde::{Deserialize, Serialize};

use super::Scheme;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ManualTheme {
    pub look: SpaceTheme,
    pub scheme: Scheme,
}

impl ManualTheme {
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            look: self.look.sanitized(),
            ..self
        }
    }
}
