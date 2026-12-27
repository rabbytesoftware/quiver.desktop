use gpui::{App, SharedString};
use quiver_theme::art::ArtGround;

pub trait IconReader {
    fn ground(
        &self,
        hue: f32,
        icon: Option<&SharedString>,
        cx: &App,
    ) -> ArtGround;

    fn look_at(
        &self,
        icon: &SharedString,
        cx: &mut App,
    );
}
