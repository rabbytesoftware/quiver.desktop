use gpui::SharedString;
use quiver_ui::{ArtLook, TileArt};

use super::route::Route;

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
