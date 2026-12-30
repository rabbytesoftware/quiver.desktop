use crate::gradient::backdrop::{nominal_under, Scheme};
use crate::gradient::rgb::{Rgb, Rgba};

const LIGHT_VEIL: f64 = 0.6;
const DARK_VEIL: f64 = 0.35;
const BLACK: Rgb = Rgb::new(0, 0, 0);
const WHITE: Rgb = Rgb::new(255, 255, 255);

pub(crate) fn veil(scheme: Scheme) -> Rgba {
    let strength = match scheme {
        Scheme::Light => LIGHT_VEIL,
        Scheme::Dark => DARK_VEIL,
    };
    Rgba::new(nominal_under(scheme).exact(), strength)
}

pub(crate) fn over_any_desktop(veil: Rgba) -> [Rgb; 2] {
    [BLACK, WHITE].map(|desktop| {
        let seen = veil.over(Rgba::new(desktop.exact(), 1.0));
        Rgb::rounded(seen.channels())
    })
}
