use gpui::SharedString;
use quiver_state::tile::{hue_for, initial_of};
use quiver_ui::ArrowIcon;

const FULL_TURN: u16 = 360;

pub fn hue_of(namespace: &str) -> f32 {
    f32::from(hue_for(namespace) % FULL_TURN)
}

pub fn icon_of(
    name: &str,
    namespace: &str,
    picture: Option<&String>,
) -> ArrowIcon {
    let picture = picture.cloned().map(SharedString::from);
    ArrowIcon::new(initial_of(name), hue_of(namespace)).picture(picture)
}
