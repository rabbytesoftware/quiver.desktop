use crate::domain::QUIVER_DESKTOP_NAMESPACE;
use crate::theme::{NamedArt, PageArt};

pub const QUIVER_BANNER: &str = "pictures/quiver-banner.svg";
pub const QUIVER_ICON: &str = "pictures/quiver-icon.svg";

pub fn quiver_art() -> NamedArt {
    NamedArt::Shown(PageArt {
        namespace: QUIVER_DESKTOP_NAMESPACE.into(),
        banner: Some(QUIVER_BANNER.into()),
        icon: Some(QUIVER_ICON.into()),
    })
}
