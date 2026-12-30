mod glass_watch;
mod what_stops_it;

use windows::UI::ViewManagement::UISettings;

pub use glass_watch::GlassWatch;

use crate::behind_windows::Glass;

pub fn glass_now() -> Glass {
    let seen = UISettings::new().and_then(|settings| what_stops_it::seen_by(&settings));
    seen.unwrap_or_else(|error| {
        log::warn!("whether Windows draws its blur is not known: {error}");
        Glass::Missing
    })
}
