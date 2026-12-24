use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context};
use quiver_theme::gradient::Backing;
use quiver_theme::{conditions, WindowCoat};

use super::layout::section;
use super::state::Gallery;
use crate::{PickerWords, WindowPaint};

const WIDTH: f32 = 480.0;
const HEIGHT: f32 = 300.0;

pub(super) fn page(
    gallery: &Gallery,
    cx: &Context<Gallery>,
) -> Vec<AnyElement> {
    let picker = vec![gallery.picker.clone().into_any_element()];
    vec![
        section("Theme picker", picker, cx),
        section(
            "Opaque window",
            vec![painted(gallery, Backing::Opaque, cx)],
            cx,
        ),
        section(
            "See-through window",
            vec![painted(gallery, Backing::Translucent, cx)],
            cx,
        ),
        section(
            "See-through window the system does not tint",
            vec![painted(gallery, Backing::Untinted, cx)],
            cx,
        ),
    ]
}

fn painted(
    gallery: &Gallery,
    backing: Backing,
    cx: &Context<Gallery>,
) -> AnyElement {
    let theme = gallery.picker.read(cx).theme();
    let coat = WindowCoat::painted(theme, conditions(gallery.mode, backing));
    let id = match backing {
        Backing::Opaque => "g-opaque",
        Backing::Translucent => "g-see-through",
        Backing::Untinted => "g-untinted",
    };
    div()
        .relative()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .child(WindowPaint::new(id, coat))
        .into_any_element()
}

pub(super) fn words() -> PickerWords {
    PickerWords {
        presets: "Presets".into(),
        strength: "Strength".into(),
        texture: "Texture".into(),
        follow_system: "Follow the system".into(),
        light: "Light".into(),
        dark: "Dark".into(),
        add_color: "Add a color".into(),
        remove_color: "Remove a color".into(),
        change_harmony: "Change the harmony".into(),
        previous_presets: "Previous presets".into(),
        more_presets: "More presets".into(),
    }
}
