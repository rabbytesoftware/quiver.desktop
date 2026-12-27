use gpui::{App, Entity, SharedString};
use quiver_theme::art::ArtGround;
use quiver_ui::IconReader;

use super::ArtReader;

pub(super) struct SharedReader(pub Entity<ArtReader>);

impl IconReader for SharedReader {
    fn ground(
        &self,
        hue: f32,
        icon: Option<&SharedString>,
        cx: &App,
    ) -> ArtGround {
        self.0.read(cx).ground(hue, icon.map(AsRef::as_ref))
    }

    fn look_at(
        &self,
        icon: &SharedString,
        cx: &mut App,
    ) {
        self.0
            .update(cx, |reader, cx| reader.look_at_icon(icon, cx));
    }
}
