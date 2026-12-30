use objc2::rc::Retained;
use objc2_app_kit::{NSAppearance, NSAppearanceCustomization as _, NSMenu};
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

#[repr(transparent)]
pub struct SystemMenu(NSMenu);

impl SystemMenu {
    pub fn wear(
        &self,
        tone: Tone,
    ) {
        dress(&self.0, appearance_of(tone).as_deref());
    }
}

fn dress(
    menu: &NSMenu,
    appearance: Option<&NSAppearance>,
) {
    menu.setAppearance(appearance);
    let items = menu.itemArray().to_vec();
    for under in items.iter().filter_map(|item| item.submenu()) {
        dress(&under, appearance);
    }
}
