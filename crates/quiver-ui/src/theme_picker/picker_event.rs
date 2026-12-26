use quiver_theme::gradient::SpaceTheme;
use quiver_theme::Mode;

#[derive(Debug, Clone, PartialEq)]
pub enum PickerEvent {
    Previewed(SpaceTheme),
    Changed(SpaceTheme),
    Scheme(Option<Mode>),
}
