use gpui::SharedString;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerWords {
    pub presets: SharedString,
    pub strength: SharedString,
    pub texture: SharedString,
    pub follow_system: SharedString,
    pub light: SharedString,
    pub dark: SharedString,
    pub add_color: SharedString,
    pub remove_color: SharedString,
    pub change_harmony: SharedString,
    pub previous_presets: SharedString,
    pub more_presets: SharedString,
}
