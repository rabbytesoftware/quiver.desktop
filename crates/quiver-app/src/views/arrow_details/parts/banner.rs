//! The header's app icon (the banner art is `views::hero_fit`, shared with the collection page).

use gpui::IntoElement;
use quiver_ui::TileArt;

pub(super) fn app_icon(
    card: &TileArt,
    image: Option<&str>,
) -> impl IntoElement {
    app_icon_sized(card, 44., image)
}

/// The arrow's `media.icon` once it has loaded; until then, or if it cannot, its monogram.
pub(super) fn app_icon_sized(
    card: &TileArt,
    size: f32,
    image: Option<&str>,
) -> impl IntoElement {
    card.arrow_icon()
        .picture(image.map(|url| url.to_owned().into()))
        .size(size)
}
