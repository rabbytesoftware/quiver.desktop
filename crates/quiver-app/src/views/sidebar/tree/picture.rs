use quiver_state::domain::ArrowEntry;
use quiver_state::tile::hue_for;
use quiver_ui::ArrowIcon;

const SIZE: f32 = 18.0;
const RADIUS: f32 = 4.0;

pub(super) fn picture(entry: &ArrowEntry) -> ArrowIcon {
    let letter: String = entry
        .name
        .chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .collect();
    ArrowIcon::new(letter, f32::from(hue_for(&entry.namespace)))
        .picture(entry.icon.clone().map(Into::into))
        .size(SIZE)
        .radius(RADIUS)
}
