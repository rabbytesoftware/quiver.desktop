use objc2::rc::Retained;
use objc2_app_kit::NSAppearance;
use objc2_foundation::NSString;

use crate::Tone;

const LIGHT: &str = "NSAppearanceNameAqua";
const DARK: &str = "NSAppearanceNameDarkAqua";

pub(super) fn appearance_of(tone: Tone) -> Option<Retained<NSAppearance>> {
    let name = match tone {
        Tone::Light => LIGHT,
        Tone::Dark => DARK,
    };
    NSAppearance::appearanceNamed(&NSString::from_str(name))
}
