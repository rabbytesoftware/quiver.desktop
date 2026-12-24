use gpui::SharedString;
use quiver_ui::{ArtLook, TileArt};

use crate::model::Route;

#[derive(Debug, Clone, PartialEq)]
pub struct OpenedCard {
    pub opens: String,
    pub place: SharedString,
    pub look: ArtLook,
    pub art: TileArt,
    pub address: String,
    pub description: String,
    pub banner: Option<String>,
}

impl OpenedCard {
    pub fn page(&self) -> Route {
        Route::arrow(self.opens.clone())
    }
}

#[cfg(test)]
impl OpenedCard {
    pub fn example(
        opens: &str,
        place: &'static str,
    ) -> Self {
        Self {
            opens: opens.into(),
            place: place.into(),
            look: ArtLook::Card,
            art: TileArt::new("Game", "acme", "G", 20.0),
            address: opens.into(),
            description: String::new(),
            banner: None,
        }
    }
}
